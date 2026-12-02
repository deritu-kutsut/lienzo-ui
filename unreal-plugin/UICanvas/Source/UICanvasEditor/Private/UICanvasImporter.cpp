#include "UICanvasImporter.h"

#include "AssetRegistry/AssetData.h"
#include "AssetRegistry/AssetRegistryModule.h"
#include "Blueprint/WidgetTree.h"
#include "ContentBrowserModule.h"
#include "DesktopPlatformModule.h"
#include "Editor.h"
#include "Engine/Font.h"
#include "Engine/FontFace.h"
#include "Engine/Texture2D.h"
#include "Fonts/CompositeFont.h"
#include "Framework/Application/SlateApplication.h"
#include "Framework/Docking/TabManager.h"
#include "HAL/FileManager.h"
#include "IContentBrowserSingleton.h"
#include "IDesktopPlatform.h"
#include "ImageCore.h"
#include "ImageUtils.h"
#include "Interfaces/IPluginManager.h"
#include "Kismet2/BlueprintEditorUtils.h"
#include "Kismet2/KismetEditorUtilities.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/FileHelper.h"
#include "Misc/PackageName.h"
#include "Misc/Paths.h"
#include "ScopedTransaction.h"
#include "Subsystems/AssetEditorSubsystem.h"
#include "UICanvasDesign.h"
#include "UICanvasLog.h"
#include "UICanvasWidget.h"
#include "UICanvasWidgetBuilder.h"
#include "UObject/Package.h"
#include "UObject/SavePackage.h"
#include "WidgetBlueprint.h"
#include "WidgetBlueprintFactory.h"

#define LOCTEXT_NAMESPACE "UICanvasImporter"

const FString FUICanvasImporter::DefaultContentRoot = TEXT("/Game/UICanvas");

namespace UICanvasImporterInternal
{
	FString SanitizeAssetName(const FString& Raw, const FString& Fallback)
	{
		FString Name = FUICanvasLogic::SanitizePascalIdentifier(Raw, Fallback);
		return Name.IsEmpty() ? Fallback : Name;
	}

	void ClearWidgetTreeSafely(UWidgetTree* Tree)
	{
		if (!Tree)
		{
			return;
		}
		TArray<UWidget*> OldWidgets;
		Tree->GetAllWidgets(OldWidgets);
		for (UWidget* W : OldWidgets)
		{
			if (W)
			{
				W->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty);
			}
		}
		Tree->RootWidget = nullptr;
	}

	void ConfigureImportedTexture(UTexture2D* Tex, bool bPixelArt)
	{
		if (!Tex)
		{
			return;
		}
		Tex->SRGB = true;
		Tex->LODGroup = TEXTUREGROUP_UI;
		Tex->MipGenSettings = TMGS_NoMipmaps;
		Tex->CompressionSettings = bPixelArt ? TC_EditorIcon : TC_Default;
		Tex->Filter = bPixelArt ? TF_Nearest : TF_Bilinear;
		Tex->AddressX = TA_Clamp;
		Tex->AddressY = TA_Clamp;
		Tex->NeverStream = true;
		Tex->UpdateResource();
		Tex->PostEditChange();
	}
}

FString FUICanvasImporter::GetBundledSamplesDirectory()
{
	if (const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("UICanvas")))
	{
		return FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources/Samples/Designs")));
	}
	return FString();
}

TArray<FString> FUICanvasImporter::ListBundledSampleFiles()
{
	TArray<FString> Files;
	const FString Dir = GetBundledSamplesDirectory();
	if (Dir.IsEmpty() || !FPaths::DirectoryExists(Dir))
	{
		return Files;
	}
	TArray<FString> Names;
	IFileManager::Get().FindFiles(Names, *FPaths::Combine(Dir, TEXT("*.json")), true, false);
	Names.Sort();
	for (const FString& Name : Names)
	{
		Files.Add(FPaths::Combine(Dir, Name));
	}
	return Files;
}

bool FUICanvasImporter::ImportDesignWithDialog()
{
	IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
	if (!DesktopPlatform)
	{
		UE_LOG(LogUICanvas, Warning, TEXT("DesktopPlatform module is unavailable."));
		return false;
	}

	const void* ParentWindowHandle = FSlateApplication::IsInitialized()
		? FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr)
		: nullptr;

	FString DefaultDir = GetBundledSamplesDirectory();
	if (DefaultDir.IsEmpty() || !FPaths::DirectoryExists(DefaultDir))
	{
		DefaultDir = FPaths::ProjectDir();
	}

	TArray<FString> SelectedFiles;
	const bool bPicked = DesktopPlatform->OpenFileDialog(
		ParentWindowHandle,
		TEXT("Import UI Canvas Design (.json)"),
		DefaultDir,
		TEXT(""),
		TEXT("UI Canvas Design (*.json)|*.json"),
		EFileDialogFlags::Multiple,
		SelectedFiles);

	if (!bPicked || SelectedFiles.Num() == 0)
	{
		return false;
	}

	UObject* LastWidgetBP = nullptr;
	int32 ImportedCount = 0;
	for (const FString& File : SelectedFiles)
	{
		const FUICanvasImportResult Res = ImportDesignFile(File, DefaultContentRoot, true);
		if (Res.bSuccess)
		{
			++ImportedCount;
			LastWidgetBP = Res.WidgetBlueprint.Get();
		}
		else
		{
			UE_LOG(LogUICanvas, Error, TEXT("Failed to import %s: %s"), *File, *Res.ErrorMessage);
		}
	}

	if (LastWidgetBP)
	{
		SyncContentBrowserToAsset(LastWidgetBP);
		OpenAssetInEditor(LastWidgetBP);
	}
	return ImportedCount > 0;
}

UTexture2D* FUICanvasImporter::CreateOrUpdateTextureAsset(
	const FString& PackagePath,
	const FString& AssetName,
	int32 Width,
	int32 Height,
	const TArray<FColor>& Pixels,
	bool bPixelArt,
	bool bSavePackage)
{
	if (Width <= 0 || Height <= 0 || Pixels.Num() < Width * Height)
	{
		return nullptr;
	}

	const FString FullPackageName = PackagePath / AssetName;
	UPackage* Package = CreatePackage(*FullPackageName);
	if (!Package)
	{
		return nullptr;
	}
	Package->FullyLoad();

	FImage Img(Width, Height, ERawImageFormat::BGRA8, EGammaSpace::sRGB);
	FMemory::Memcpy(Img.RawData.GetData(), Pixels.GetData(), static_cast<SIZE_T>(Width) * Height * sizeof(FColor));

	UTexture2D* Existing = FindObject<UTexture2D>(Package, *AssetName);
	if (Existing)
	{
		Existing->Modify();
		Existing->Source.Init(Img);
		UICanvasImporterInternal::ConfigureImportedTexture(Existing, bPixelArt);
		Package->MarkPackageDirty();
		if (bSavePackage)
		{
			SaveAssetPackage(Existing);
		}
		return Existing;
	}

	UTexture2D* NewTex = Cast<UTexture2D>(FImageUtils::CreateTexture(
		ETextureClass::TwoD,
		Img,
		Package,
		AssetName,
		RF_Public | RF_Standalone,
		false));
	if (!NewTex)
	{
		return nullptr;
	}

	UICanvasImporterInternal::ConfigureImportedTexture(NewTex, bPixelArt);
	FAssetRegistryModule::AssetCreated(NewTex);
	Package->MarkPackageDirty();
	if (bSavePackage)
	{
		SaveAssetPackage(NewTex);
	}
	return NewTex;
}

bool FUICanvasImporter::SaveAssetPackage(UObject* Asset)
{
	if (!Asset)
	{
		return false;
	}
	UPackage* Package = Asset->GetOutermost();
	if (!Package || Package == GetTransientPackage())
	{
		return false;
	}
	FString Filename;
	if (!FPackageName::TryConvertLongPackageNameToFilename(Package->GetName(), Filename, FPackageName::GetAssetPackageExtension()))
	{
		return false;
	}
	IFileManager::Get().MakeDirectory(*FPaths::GetPath(Filename), true);

	FSavePackageArgs SaveArgs;
	SaveArgs.TopLevelFlags = RF_Public | RF_Standalone;
	SaveArgs.SaveFlags = SAVE_NoError;
	SaveArgs.bWarnOfLongFilename = false;
	return UPackage::SavePackage(Package, Asset, *Filename, SaveArgs);
}

FUICanvasImportResult FUICanvasImporter::ImportDesignFile(
	const FString& JsonFilePath,
	const FString& ContentRoot,
	bool bSavePackages)
{
	FUICanvasImportResult Result;
	Result.SourceJsonPath = JsonFilePath;

	FString JsonText;
	if (!FFileHelper::LoadFileToString(JsonText, *JsonFilePath))
	{
		Result.ErrorMessage = FString::Printf(TEXT("Could not read file: %s"), *JsonFilePath);
		return Result;
	}

	FUICanvasDesignData Parsed;
	if (!FUICanvasLogic::ParseDesignJson(JsonText, Parsed, Result.ErrorMessage))
	{
		return Result;
	}

	const FString CleanClassName = GetDesignAssetBaseName(Parsed, JsonFilePath);
	if (Parsed.Canvas.ClassName.IsEmpty())
	{
		Parsed.Canvas.ClassName = CleanClassName;
	}
	// Read before any source file is: a file that changes during the import is newer and is imported again.
	const FDateTime SourceTimestamp = GetNewestSourceTimestamp(JsonFilePath, Parsed);

	const FScopedTransaction Transaction(LOCTEXT("ImportDesignTx", "Import UI Canvas Design"));

	const FString DesignsFolder = ContentRoot / TEXT("Designs");
	const FString WidgetsFolder = ContentRoot / TEXT("Widgets");
	const FString SpritesFolder = ContentRoot / TEXT("Sprites");
	const FString FontsFolder = ContentRoot / TEXT("Fonts");
	const FString GeneratedFolder = ContentRoot / TEXT("Sprites/Generated");
	const FString BaseDir = FPaths::GetPath(JsonFilePath);

	// 1. Create or update UUICanvasDesign data asset (DA_<ClassName>).
	const FString DesignAssetName = TEXT("DA_") + CleanClassName;
	const FString DesignPackageName = DesignsFolder / DesignAssetName;
	UPackage* DesignPackage = CreatePackage(*DesignPackageName);
	if (!DesignPackage)
	{
		Result.ErrorMessage = FString::Printf(TEXT("Failed to create package %s"), *DesignPackageName);
		return Result;
	}
	DesignPackage->FullyLoad();

	UUICanvasDesign* DesignAsset = FindObject<UUICanvasDesign>(DesignPackage, *DesignAssetName);
	const bool bNewDesign = (DesignAsset == nullptr);
	if (bNewDesign)
	{
		DesignAsset = NewObject<UUICanvasDesign>(DesignPackage, *DesignAssetName, RF_Public | RF_Standalone);
	}
	else
	{
		DesignAsset->Modify();
	}

	DesignAsset->Data = Parsed;
	DesignAsset->SourceFilePath = FPaths::ConvertRelativePathToFull(JsonFilePath);
	DesignAsset->SourceTimestamp = SourceTimestamp;
	DesignAsset->Sprites.Reset();
	DesignAsset->Gradients.Reset();

	// 2. Import referenced PNG sprites and generate persistent diagonal gradient textures.
	TMap<FString, TObjectPtr<UTexture2D>> CachedDiskSprites;
	TMap<FString, TObjectPtr<UTexture2D>> CachedGradients;

	for (const FUICanvasElementSpec& El : Parsed.Elements)
	{
		if (!El.Image.Source.IsEmpty())
		{
			const FString DiskPath = FUICanvasWidgetBuilder::ResolveSpriteFilePathOnDisk(El.Image.Source, BaseDir);
			if (!DiskPath.IsEmpty())
			{
				UTexture2D* Tex = nullptr;
				if (const TObjectPtr<UTexture2D>* Already = CachedDiskSprites.Find(DiskPath))
				{
					Tex = Already->Get();
				}
				else
				{
					FImage LoadedImg;
					if (FImageUtils::LoadImage(*DiskPath, LoadedImg))
					{
						FImage BgraImg;
						LoadedImg.CopyTo(BgraImg, ERawImageFormat::BGRA8, EGammaSpace::sRGB);
						TArray<FColor> Pixels;
						Pixels.SetNumUninitialized(BgraImg.SizeX * BgraImg.SizeY);
						FMemory::Memcpy(Pixels.GetData(), BgraImg.RawData.GetData(), Pixels.Num() * sizeof(FColor));
						const FString TexName = TEXT("T_") + UICanvasImporterInternal::SanitizeAssetName(FPaths::GetBaseFilename(DiskPath), TEXT("Sprite"));
						Tex = CreateOrUpdateTextureAsset(SpritesFolder, TexName, BgraImg.SizeX, BgraImg.SizeY, Pixels, Parsed.Canvas.bPixelArt, bSavePackages);
						if (Tex)
						{
							CachedDiskSprites.Add(DiskPath, Tex);
							Result.ImportedSpriteCount++;
						}
					}
				}
				if (Tex)
				{
					DesignAsset->Sprites.Add(El.Image.Source, Tex);
					DesignAsset->Sprites.Add(FPaths::GetCleanFilename(El.Image.Source.Replace(TEXT("\\"), TEXT("/"))), Tex);
				}
			}
			else
			{
				UE_LOG(LogUICanvas, Warning, TEXT("Sprite \"%s\" referenced by %s was not found on disk."), *El.Image.Source, *JsonFilePath);
			}
		}

		if (El.Image.bUseGradient)
		{
			const FString GradKey = UUICanvasDesign::MakeGradientKey(El.Image.ColorHex, El.Image.GradientToHex);
			if (!CachedGradients.Contains(GradKey))
			{
				FLinearColor ColorA, ColorB;
				FUICanvasLogic::ParseHexColor(El.Image.ColorHex, 1.0f, ColorA);
				FUICanvasLogic::ParseHexColor(El.Image.GradientToHex, 1.0f, ColorB);
				int32 Size = 0;
				TArray<FColor> Pixels;
				FUICanvasLogic::GenerateGradientPixels(ColorA, ColorB, Size, Pixels);
				const FString TexName = TEXT("T_Grad_") + UICanvasImporterInternal::SanitizeAssetName(GradKey, TEXT("Gradient"));
				UTexture2D* GradTex = CreateOrUpdateTextureAsset(GeneratedFolder, TexName, Size, Size, Pixels, Parsed.Canvas.bPixelArt, bSavePackages);
				if (GradTex)
				{
					CachedGradients.Add(GradKey, GradTex);
					DesignAsset->Gradients.Add(GradKey, GradTex);
					Result.GeneratedGradientCount++;
				}
			}
		}
	}

	// 2b. Fonts shipped next to the design (Lienzo UI copies them to LienzoUI/Fonts/<Family>.ttf|otf|ttc).
	// A family the user mapped to a font of their own (outside <ContentRoot>/Fonts) keeps that font.
	{
		TSet<FString> Families;
		for (const FUICanvasElementSpec& El : Parsed.Elements)
		{
			if (!El.Text.Font.IsEmpty())
			{
				Families.Add(El.Text.Font);
			}
		}
		for (const FString& Family : Families)
		{
			if (const TObjectPtr<UObject>* Mapped = DesignAsset->Fonts.Find(Family))
			{
				if (Mapped->Get() && !Mapped->Get()->GetOutermost()->GetName().StartsWith(FontsFolder + TEXT("/")))
				{
					continue;
				}
			}
			const FString FontFile = ResolveFontFileOnDisk(Family, BaseDir);
			if (FontFile.IsEmpty())
			{
				continue;
			}
			const FString FontName = UICanvasImporterInternal::SanitizeAssetName(Family, TEXT("Font"));
			if (UFont* Font = CreateOrUpdateFontAsset(FontsFolder, FontName, FontFile, bSavePackages))
			{
				DesignAsset->Fonts.Add(Family, Font);
				Result.ImportedFontCount++;
			}
		}
	}

	if (bNewDesign)
	{
		FAssetRegistryModule::AssetCreated(DesignAsset);
	}
	DesignPackage->MarkPackageDirty();
	if (bSavePackages)
	{
		SaveAssetPackage(DesignAsset);
	}

	// 3. Create or update editable UMG Widget Blueprint (WBP_<ClassName>).
	const FString WidgetAssetName = TEXT("WBP_") + CleanClassName;
	const FString WidgetPackageName = WidgetsFolder / WidgetAssetName;
	UPackage* WidgetPackage = CreatePackage(*WidgetPackageName);
	if (!WidgetPackage)
	{
		Result.ErrorMessage = FString::Printf(TEXT("Failed to create widget package %s"), *WidgetPackageName);
		return Result;
	}
	WidgetPackage->FullyLoad();

	UWidgetBlueprint* WidgetBP = FindObject<UWidgetBlueprint>(WidgetPackage, *WidgetAssetName);
	const bool bNewWidgetBP = (WidgetBP == nullptr);
	if (bNewWidgetBP)
	{
		UWidgetBlueprintFactory* Factory = NewObject<UWidgetBlueprintFactory>();
		Factory->BlueprintType = BPTYPE_Normal;
		Factory->ParentClass = UUICanvasWidget::StaticClass();
		WidgetBP = Cast<UWidgetBlueprint>(Factory->FactoryCreateNew(
			UWidgetBlueprint::StaticClass(),
			WidgetPackage,
			FName(*WidgetAssetName),
			RF_Public | RF_Standalone,
			nullptr,
			GWarn));
	}
	else
	{
		WidgetBP->Modify();
	}

	if (!WidgetBP || !WidgetBP->WidgetTree)
	{
		Result.ErrorMessage = FString::Printf(TEXT("Failed to create UWidgetBlueprint %s"), *WidgetPackageName);
		return Result;
	}

	UICanvasImporterInternal::ClearWidgetTreeSafely(WidgetBP->WidgetTree);

	FUICanvasBuildContext BuildContext;
	BuildContext.DesignAsset = DesignAsset;
	BuildContext.SourceDirectory = BaseDir;

	TArray<FUICanvasElementBinding> Bindings;
	FUICanvasWidgetBuilder::PopulateWidgetTree(WidgetBP->WidgetTree, DesignAsset->Data, BuildContext, Bindings);

	FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBP);
	FKismetEditorUtilities::CompileBlueprint(WidgetBP);

	if (WidgetBP->GeneratedClass)
	{
		if (UUICanvasWidget* CDO = Cast<UUICanvasWidget>(WidgetBP->GeneratedClass->GetDefaultObject()))
		{
			CDO->Modify();
			CDO->Design = DesignAsset;
			CDO->ElementBindings = Bindings;
			CDO->ReferenceResolution = DesignAsset->Data.Canvas.ReferenceResolution;
			CDO->ScaleMatch = DesignAsset->Data.Canvas.MatchWidthOrHeight;
			CDO->bExecuteEmbeddedOnClickScripts = DesignAsset->bExecuteEmbeddedOnClickScripts;
		}
	}

	FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBP);
	if (bNewWidgetBP)
	{
		FAssetRegistryModule::AssetCreated(WidgetBP);
	}
	WidgetPackage->MarkPackageDirty();
	if (bSavePackages)
	{
		SaveAssetPackage(WidgetBP);
	}

	Result.bSuccess = true;
	Result.DesignAsset = DesignAsset;
	Result.WidgetBlueprint = WidgetBP;
	Result.ElementCount = Parsed.Elements.Num();

	UE_LOG(LogUICanvas, Log, TEXT("Imported \"%s\" (%d elements, %d sprites, %d gradients) -> %s & %s"),
		*Parsed.Canvas.Name, Result.ElementCount, Result.ImportedSpriteCount, Result.GeneratedGradientCount,
		*DesignPackageName, *WidgetPackageName);
	return Result;
}

FUICanvasImportResult FUICanvasImporter::ImportBundledSample(const FString& SampleFileName, const FString& ContentRoot, bool bSavePackages)
{
	const FString FullPath = FPaths::Combine(GetBundledSamplesDirectory(), SampleFileName);
	return ImportDesignFile(FullPath, ContentRoot, bSavePackages);
}

int32 FUICanvasImporter::ImportAllBundledSamples(const FString& ContentRoot)
{
	const TArray<FString> Samples = ListBundledSampleFiles();
	int32 Count = 0;
	UObject* LastBP = nullptr;
	for (const FString& File : Samples)
	{
		const FUICanvasImportResult Res = ImportDesignFile(File, ContentRoot, true);
		if (Res.bSuccess)
		{
			++Count;
			LastBP = Res.WidgetBlueprint.Get();
		}
	}
	if (LastBP)
	{
		SyncContentBrowserToAsset(LastBP);
	}
	UE_LOG(LogUICanvas, Log, TEXT("Imported %d / %d bundled UI Canvas sample designs."), Count, Samples.Num());
	return Count;
}

int32 FUICanvasImporter::RebuildAllImportedDesigns()
{
	const TArray<UUICanvasDesign*> Designs = FindAllImportedDesigns();
	int32 Rebuilt = 0;
	for (UUICanvasDesign* Design : Designs)
	{
		if (!Design || Design->SourceFilePath.IsEmpty() || !FPaths::FileExists(Design->SourceFilePath))
		{
			continue;
		}
		// Derive content root from the existing design package path ("<Root>/Designs/DA_*").
		FString PackagePath = FPackageName::GetLongPackagePath(Design->GetOutermost()->GetName());
		FString ContentRoot = DefaultContentRoot;
		if (PackagePath.EndsWith(TEXT("/Designs")))
		{
			ContentRoot = PackagePath.LeftChop(8);
		}
		const FUICanvasImportResult Res = ImportDesignFile(Design->SourceFilePath, ContentRoot, true);
		if (Res.bSuccess)
		{
			++Rebuilt;
		}
	}
	UE_LOG(LogUICanvas, Log, TEXT("Rebuilt %d UI Canvas designs."), Rebuilt);
	return Rebuilt;
}

TArray<UUICanvasDesign*> FUICanvasImporter::FindAllImportedDesigns()
{
	TArray<UUICanvasDesign*> Result;
	FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
	TArray<FAssetData> Assets;
	AssetRegistryModule.Get().GetAssetsByClass(UUICanvasDesign::StaticClass()->GetClassPathName(), Assets, true);
	for (const FAssetData& Data : Assets)
	{
		if (UUICanvasDesign* Design = Cast<UUICanvasDesign>(Data.GetAsset()))
		{
			Result.Add(Design);
		}
	}
	return Result;
}

UUICanvasDesign* FUICanvasImporter::FindImportedDesignByClassName(const FString& ClassName)
{
	const FString Clean = UICanvasImporterInternal::SanitizeAssetName(ClassName, ClassName);
	for (UUICanvasDesign* Design : FindAllImportedDesigns())
	{
		if (!Design)
		{
			continue;
		}
		if (Design->Data.Canvas.ClassName.Equals(ClassName, ESearchCase::IgnoreCase)
			|| Design->Data.Canvas.ClassName.Equals(Clean, ESearchCase::IgnoreCase)
			|| Design->GetName().Equals(TEXT("DA_") + Clean, ESearchCase::IgnoreCase))
		{
			return Design;
		}
	}
	return nullptr;
}

UWidgetBlueprint* FUICanvasImporter::FindGeneratedWidgetBlueprint(const FString& ClassName, const FString& ContentRoot)
{
	const FString Clean = UICanvasImporterInternal::SanitizeAssetName(ClassName, ClassName);
	const FString ObjectPath = FString::Printf(TEXT("%s/Widgets/WBP_%s.WBP_%s"), *ContentRoot, *Clean, *Clean);
	return LoadObject<UWidgetBlueprint>(nullptr, *ObjectPath);
}

bool FUICanvasImporter::OpenAssetInEditor(UObject* Asset)
{
	if (!Asset || !GEditor)
	{
		return false;
	}
	if (UAssetEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
	{
		return Subsystem->OpenEditorForAsset(Asset);
	}
	return false;
}

void FUICanvasImporter::SyncContentBrowserToAsset(UObject* Asset)
{
	if (!Asset || !FModuleManager::Get().IsModuleLoaded(TEXT("ContentBrowser")))
	{
		return;
	}
	FContentBrowserModule& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
	TArray<UObject*> Objects;
	Objects.Add(Asset);
	ContentBrowser.Get().SyncBrowserToAssets(Objects);
}

bool FUICanvasImporter::ExportViewCppStubs(const UUICanvasDesign* Design, const FString& OutputDirectory, TArray<FString>& OutWrittenFiles)
{
	OutWrittenFiles.Reset();
	if (!Design || OutputDirectory.IsEmpty())
	{
		return false;
	}
	IFileManager::Get().MakeDirectory(*OutputDirectory, true);

	const FString Stem = FUICanvasLogic::SanitizePascalIdentifier(Design->Data.Canvas.ClassName, TEXT("CanvasScreen"));
	const FString BaseH = FPaths::Combine(OutputDirectory, Stem + TEXT("ViewBase.h"));
	const FString BaseCpp = FPaths::Combine(OutputDirectory, Stem + TEXT("ViewBase.cpp"));
	const FString ViewH = FPaths::Combine(OutputDirectory, Stem + TEXT("View.h"));
	const FString ViewCpp = FPaths::Combine(OutputDirectory, Stem + TEXT("View.cpp"));

	bool bOk = true;
	if (FFileHelper::SaveStringToFile(FUICanvasLogic::GenerateViewBaseHeaderCode(Design->Data), *BaseH, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
	{
		OutWrittenFiles.Add(BaseH);
	}
	else { bOk = false; }

	if (FFileHelper::SaveStringToFile(FUICanvasLogic::GenerateViewBaseSourceCode(Design->Data), *BaseCpp, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
	{
		OutWrittenFiles.Add(BaseCpp);
	}
	else { bOk = false; }

	// User subclass files are created once and never overwritten (same contract as Unity EditorGUI).
	if (!FPaths::FileExists(ViewH))
	{
		if (FFileHelper::SaveStringToFile(FUICanvasLogic::GenerateViewSubclassHeaderCode(Design->Data), *ViewH, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
		{
			OutWrittenFiles.Add(ViewH);
		}
		else { bOk = false; }
	}
	if (!FPaths::FileExists(ViewCpp))
	{
		if (FFileHelper::SaveStringToFile(FUICanvasLogic::GenerateViewSubclassSourceCode(Design->Data), *ViewCpp, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
		{
			OutWrittenFiles.Add(ViewCpp);
		}
		else { bOk = false; }
	}

	return bOk;
}

FString FUICanvasImporter::GetDesignAssetBaseName(const FUICanvasDesignData& Parsed, const FString& JsonFilePath)
{
	const FString FileStem = FPaths::GetBaseFilename(JsonFilePath);
	return UICanvasImporterInternal::SanitizeAssetName(
		Parsed.Canvas.ClassName.IsEmpty() ? FileStem : Parsed.Canvas.ClassName,
		TEXT("CanvasScreen"));
}

FString FUICanvasImporter::ResolveFontFileOnDisk(const FString& Family, const FString& BaseDir)
{
	// The family name becomes a file name: nothing that could leave the font folders.
	if (Family.IsEmpty() || Family.Contains(TEXT("/")) || Family.Contains(TEXT("\\")) || Family.Contains(TEXT(".."))
		|| Family.Contains(TEXT(":")))
	{
		return FString();
	}
	TArray<FString> Folders;
	if (!BaseDir.IsEmpty())
	{
		Folders.Add(FPaths::Combine(FPaths::GetPath(BaseDir), TEXT("Fonts")));
		Folders.Add(FPaths::Combine(BaseDir, TEXT("Fonts")));
	}
	Folders.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("LienzoUI/Fonts")));
	static const TCHAR* Extensions[] = { TEXT("ttf"), TEXT("otf"), TEXT("ttc") };
	for (const FString& Folder : Folders)
	{
		for (const TCHAR* Ext : Extensions)
		{
			const FString Candidate = FPaths::Combine(Folder, Family + TEXT(".") + Ext);
			if (FPaths::FileExists(Candidate))
			{
				return FPaths::ConvertRelativePathToFull(Candidate);
			}
		}
	}
	return FString();
}

FDateTime FUICanvasImporter::GetNewestSourceTimestamp(const FString& JsonFilePath, const FUICanvasDesignData& Parsed)
{
	IFileManager& FM = IFileManager::Get();
	FDateTime Newest = FM.GetTimeStamp(*JsonFilePath);
	const FString BaseDir = FPaths::GetPath(JsonFilePath);
	TSet<FString> Seen;
	auto Consider = [&](const FString& Path)
	{
		if (!Path.IsEmpty() && !Seen.Contains(Path))
		{
			Seen.Add(Path);
			const FDateTime T = FM.GetTimeStamp(*Path);
			if (T != FDateTime::MinValue() && T > Newest)
			{
				Newest = T;
			}
		}
	};
	for (const FUICanvasElementSpec& El : Parsed.Elements)
	{
		if (!El.Image.Source.IsEmpty())
		{
			Consider(FUICanvasWidgetBuilder::ResolveSpriteFilePathOnDisk(El.Image.Source, BaseDir));
		}
		if (!El.Text.Font.IsEmpty())
		{
			Consider(ResolveFontFileOnDisk(El.Text.Font, BaseDir));
		}
	}
	return Newest;
}

UFont* FUICanvasImporter::CreateOrUpdateFontAsset(const FString& PackagePath, const FString& BaseName, const FString& FontFilePath, bool bSavePackages)
{
	TArray<uint8> Bytes;
	if (!FFileHelper::LoadFileToArray(Bytes, *FontFilePath) || Bytes.Num() == 0)
	{
		UE_LOG(LogUICanvas, Warning, TEXT("Could not read the font file %s."), *FontFilePath);
		return nullptr;
	}

	// Font face: the raw .ttf / .otf / .ttc bytes, stored inline in the asset.
	const FString FaceName = TEXT("FF_") + BaseName;
	UPackage* FacePackage = CreatePackage(*(PackagePath / FaceName));
	if (!FacePackage)
	{
		return nullptr;
	}
	FacePackage->FullyLoad();
	UFontFace* Face = FindObject<UFontFace>(FacePackage, *FaceName);
	const bool bNewFace = (Face == nullptr);
	if (bNewFace)
	{
		Face = NewObject<UFontFace>(FacePackage, *FaceName, RF_Public | RF_Standalone);
	}
	else
	{
		Face->Modify();
	}
	Face->LoadingPolicy = EFontLoadingPolicy::Inline;
	// InitializeFromBulkData only fills an empty face: an update starts from fresh data (Slate keeps the old one alive).
	Face->FontFaceData = FFontFaceData::MakeFontFaceData();
	Face->InitializeFromBulkData(FontFilePath, EFontHinting::Default, Bytes.GetData(), Bytes.Num());
	Face->PostEditChange();
	if (bNewFace)
	{
		FAssetRegistryModule::AssetCreated(Face);
	}
	FacePackage->MarkPackageDirty();
	if (bSavePackages)
	{
		SaveAssetPackage(Face);
	}

	// Runtime font: one typeface whose Regular / Bold / Italic / BoldItalic entries all use that face, so the
	// typeface names the widget builder asks for always resolve.
	const FString FontName = TEXT("F_") + BaseName;
	UPackage* FontPackage = CreatePackage(*(PackagePath / FontName));
	if (!FontPackage)
	{
		return nullptr;
	}
	FontPackage->FullyLoad();
	UFont* Font = FindObject<UFont>(FontPackage, *FontName);
	const bool bNewFont = (Font == nullptr);
	if (bNewFont)
	{
		Font = NewObject<UFont>(FontPackage, *FontName, RF_Public | RF_Standalone);
	}
	else
	{
		Font->Modify();
	}
	Font->FontCacheType = EFontCacheType::Runtime;
	FCompositeFont& Composite = Font->GetMutableInternalCompositeFont();
	Composite.DefaultTypeface.Fonts.Reset();
	for (const TCHAR* Typeface : { TEXT("Regular"), TEXT("Bold"), TEXT("Italic"), TEXT("BoldItalic") })
	{
		FTypefaceEntry& Entry = Composite.DefaultTypeface.Fonts.Emplace_GetRef(FName(Typeface));
		Entry.Font = FFontData(Face);
	}
	Font->PostEditChange();
	if (bNewFont)
	{
		FAssetRegistryModule::AssetCreated(Font);
	}
	FontPackage->MarkPackageDirty();
	if (bSavePackages)
	{
		SaveAssetPackage(Font);
	}
	return Font;
}

void FUICanvasImporter::OpenSessionFrontend()
{
	if (FSlateApplication::IsInitialized())
	{
		FGlobalTabmanager::Get()->TryInvokeTab(FName(TEXT("SessionFrontend")));
	}
}

#undef LOCTEXT_NAMESPACE
