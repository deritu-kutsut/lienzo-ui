#include "CoreMinimal.h"
#include "Misc/AutomationTest.h"

#if WITH_DEV_AUTOMATION_TESTS

#include "Engine/Font.h"
#include "HAL/FileManager.h"
#include "Interfaces/IPluginManager.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/FileHelper.h"
#include "Misc/Guid.h"
#include "Misc/PackageName.h"
#include "Misc/Paths.h"
#include "UICanvasAutoImporter.h"
#include "UICanvasDesign.h"
#include "UICanvasImporter.h"
#include "UICanvasWidget.h"
#include "UICanvasWidgetBuilder.h"
#include "WidgetBlueprint.h"

namespace UICanvasAutoImportTestsInternal
{
	constexpr EAutomationTestFlags Flags = EAutomationTestFlags::EditorContext | EAutomationTestFlags::EngineFilter;

	/** A throw-away "<Saved>/UICanvasAutoImportTest_<guid>/LienzoUI" folder with Designs / Sprites / Fonts. */
	struct FTempLienzoFolder
	{
		FString Root;
		FString LienzoDir;

		FTempLienzoFolder()
		{
			Root = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("UICanvasAutoImportTest_") + FGuid::NewGuid().ToString(EGuidFormats::Digits)));
			LienzoDir = FPaths::Combine(Root, TEXT("LienzoUI"));
			IFileManager::Get().MakeDirectory(*FPaths::Combine(LienzoDir, TEXT("Designs")), true);
			IFileManager::Get().MakeDirectory(*FPaths::Combine(LienzoDir, TEXT("Sprites")), true);
			IFileManager::Get().MakeDirectory(*FPaths::Combine(LienzoDir, TEXT("Fonts")), true);
		}

		~FTempLienzoFolder()
		{
			IFileManager::Get().DeleteDirectory(*Root, false, true);
		}
	};

	FString PluginDir()
	{
		const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("UICanvas"));
		return Plugin ? FPaths::ConvertRelativePathToFull(Plugin->GetBaseDir()) : FString();
	}

	/**
	 * Writes a Lienzo UI style export of the bundled HUDPixelArt sample: class LienzoAutoImportTest, one picture under
	 * LienzoUI/Sprites with a name the bundled samples do not have, one font under LienzoUI/Fonts.
	 */
	bool WriteLienzoExport(const FTempLienzoFolder& Folder, FString& OutJsonPath)
	{
		const FString Samples = FPaths::Combine(PluginDir(), TEXT("Resources/Samples"));
		FString Json;
		if (!FFileHelper::LoadFileToString(Json, *FPaths::Combine(Samples, TEXT("Designs/HUDPixelArt.json"))))
		{
			return false;
		}
		Json.ReplaceInline(TEXT("\"className\": \"HUDPixelArt\""), TEXT("\"className\": \"LienzoAutoImportTest\""));
		Json.ReplaceInline(TEXT("Assets/EditorGUI/Sprites/espada.png"), TEXT("LienzoUI/Sprites/lienzo_test_sword.png"));
		const int32 FontAt = Json.Find(TEXT("\"font\": \"\""));
		if (FontAt != INDEX_NONE)
		{
			Json = Json.Left(FontAt) + TEXT("\"font\": \"Lienzo Test Font\"") + Json.RightChop(FontAt + 10);
		}
		OutJsonPath = FPaths::Combine(Folder.LienzoDir, TEXT("Designs/LienzoAutoImportTest.json"));
		const bool bSprite = IFileManager::Get().Copy(*FPaths::Combine(Folder.LienzoDir, TEXT("Sprites/lienzo_test_sword.png")), *FPaths::Combine(Samples, TEXT("Sprites/espada.png"))) == COPY_OK;
		const bool bFont = IFileManager::Get().Copy(*FPaths::Combine(Folder.LienzoDir, TEXT("Fonts/Lienzo Test Font.ttf")), *FPaths::Combine(FPaths::EngineContentDir(), TEXT("Slate/Fonts/Roboto-Regular.ttf"))) == COPY_OK;
		return bSprite && bFont && FontAt != INDEX_NONE && FFileHelper::SaveStringToFile(Json, *OutJsonPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM);
	}
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasAutoImportResolutionTest, "Deritu.UICanvas.AutoImport.SpriteAndFontResolution", UICanvasAutoImportTestsInternal::Flags)
bool FUICanvasAutoImportResolutionTest::RunTest(const FString& Parameters)
{
	using namespace UICanvasAutoImportTestsInternal;
	const FTempLienzoFolder Folder;
	FString JsonPath;
	TestTrue(TEXT("Lienzo UI export written"), WriteLienzoExport(Folder, JsonPath));
	const FString DesignsDir = FPaths::GetPath(JsonPath);
	const FString Expected = FPaths::Combine(Folder.LienzoDir, TEXT("Sprites/lienzo_test_sword.png"));

	// Lienzo UI's project-relative path and the Unity-style path both resolve next to the Designs folder.
	TestTrue(TEXT("LienzoUI/Sprites/<file> resolves"), FPaths::IsSamePath(FUICanvasWidgetBuilder::ResolveSpriteFilePathOnDisk(TEXT("LienzoUI/Sprites/lienzo_test_sword.png"), DesignsDir), Expected));
	TestTrue(TEXT("Assets/EditorGUI/Sprites/<file> resolves"), FPaths::IsSamePath(FUICanvasWidgetBuilder::ResolveSpriteFilePathOnDisk(TEXT("Assets/EditorGUI/Sprites/lienzo_test_sword.png"), DesignsDir), Expected));
	TestTrue(TEXT("Missing sprite resolves to nothing"), FUICanvasWidgetBuilder::ResolveSpriteFilePathOnDisk(TEXT("LienzoUI/Sprites/no_such_picture.png"), DesignsDir).IsEmpty());

	TestTrue(TEXT("Font family resolves to LienzoUI/Fonts/<Family>.ttf"), FPaths::IsSamePath(FUICanvasImporter::ResolveFontFileOnDisk(TEXT("Lienzo Test Font"), DesignsDir), FPaths::Combine(Folder.LienzoDir, TEXT("Fonts/Lienzo Test Font.ttf"))));
	TestTrue(TEXT("Unknown font family resolves to nothing"), FUICanvasImporter::ResolveFontFileOnDisk(TEXT("No Such Font"), DesignsDir).IsEmpty());
	TestTrue(TEXT("A family with a path never leaves the font folders"), FUICanvasImporter::ResolveFontFileOnDisk(TEXT("../Fonts/Lienzo Test Font"), DesignsDir).IsEmpty());

	// The newest source time includes the pictures and fonts the design uses.
	FString JsonText;
	FUICanvasDesignData Parsed;
	FString Error;
	TestTrue(TEXT("Exported JSON parses"), FFileHelper::LoadFileToString(JsonText, *JsonPath) && FUICanvasLogic::ParseDesignJson(JsonText, Parsed, Error));
	const FDateTime Future = FDateTime::UtcNow() + FTimespan::FromMinutes(5);
	IFileManager::Get().SetTimeStamp(*FPaths::Combine(Folder.LienzoDir, TEXT("Fonts/Lienzo Test Font.ttf")), Future);
	TestTrue(TEXT("A newer font file makes the design newer"), FUICanvasImporter::GetNewestSourceTimestamp(JsonPath, Parsed) >= Future - FTimespan::FromSeconds(2));
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasAutoImportFolderTest, "Deritu.UICanvas.AutoImport.ImportsNewAndChangedDesigns", UICanvasAutoImportTestsInternal::Flags)
bool FUICanvasAutoImportFolderTest::RunTest(const FString& Parameters)
{
	using namespace UICanvasAutoImportTestsInternal;
	const FTempLienzoFolder Folder;
	FString JsonPath;
	if (!TestTrue(TEXT("Lienzo UI export written"), WriteLienzoExport(Folder, JsonPath)))
	{
		return false;
	}
	// In-memory packages only: nothing is saved into the project's Content folder.
	const FString TempRoot = FString::Printf(TEXT("/Temp/UICanvasAutoImportTest%s"), *FGuid::NewGuid().ToString(EGuidFormats::Digits));

	TestEqual(TEXT("One design listed"), FUICanvasAutoImporter::ListDesignFiles(Folder.LienzoDir).Num(), 1);
	FString Reason;
	TestTrue(TEXT("A new design needs an import"), FUICanvasAutoImporter::NeedsImport(JsonPath, TempRoot, &Reason));
	TestEqual(TEXT("Reason is 'new'"), Reason, FString(TEXT("new")));

	TArray<FString> Imported;
	TestEqual(TEXT("First scan imports the design"), FUICanvasAutoImporter::ImportFolder(Folder.LienzoDir, TempRoot, false, false, &Imported), 1);
	const FString DesignPath = TempRoot / TEXT("Designs/DA_LienzoAutoImportTest.DA_LienzoAutoImportTest");
	const FString WidgetPath = TempRoot / TEXT("Widgets/WBP_LienzoAutoImportTest.WBP_LienzoAutoImportTest");
	const UUICanvasDesign* Design = FindObject<UUICanvasDesign>(nullptr, *DesignPath);
	const UWidgetBlueprint* Widget = FindObject<UWidgetBlueprint>(nullptr, *WidgetPath);
	TestNotNull(TEXT("DA_LienzoAutoImportTest created"), Design);
	TestNotNull(TEXT("WBP_LienzoAutoImportTest created"), Widget);
	if (Design)
	{
		TestTrue(TEXT("Sprite from LienzoUI/Sprites imported"), Design->ResolveSprite(TEXT("LienzoUI/Sprites/lienzo_test_sword.png")) != nullptr);
		const TObjectPtr<UObject>* Font = Design->Fonts.Find(TEXT("Lienzo Test Font"));
		TestTrue(TEXT("Font from LienzoUI/Fonts imported as a UFont"), Font && Cast<UFont>(Font->Get()) != nullptr);
		TestTrue(TEXT("Source timestamp recorded"), Design->SourceTimestamp > FDateTime::MinValue());
	}
	if (Widget)
	{
		TestNotNull(TEXT("WBP compiled"), Widget->GeneratedClass.Get());
	}

	TestFalse(TEXT("Up to date after the import"), FUICanvasAutoImporter::NeedsImport(JsonPath, TempRoot, &Reason));
	TestEqual(TEXT("Second scan imports nothing"), FUICanvasAutoImporter::ImportFolder(Folder.LienzoDir, TempRoot, false), 0);

	// A newer picture (same JSON) brings the design back in.
	IFileManager::Get().SetTimeStamp(*FPaths::Combine(Folder.LienzoDir, TEXT("Sprites/lienzo_test_sword.png")), FDateTime::UtcNow() + FTimespan::FromMinutes(5));
	TestTrue(TEXT("A newer picture needs a re-import"), FUICanvasAutoImporter::NeedsImport(JsonPath, TempRoot, &Reason));
	TestEqual(TEXT("Reason is 'changed'"), Reason, FString(TEXT("changed")));
	TestEqual(TEXT("Changed design re-imported"), FUICanvasAutoImporter::ImportFolder(Folder.LienzoDir, TempRoot, false), 1);

	// A newer JSON too.
	IFileManager::Get().SetTimeStamp(*JsonPath, FDateTime::UtcNow() + FTimespan::FromMinutes(10));
	TestEqual(TEXT("Newer JSON re-imported"), FUICanvasAutoImporter::ImportFolder(Folder.LienzoDir, TempRoot, false), 1);
	TestEqual(TEXT("Then nothing"), FUICanvasAutoImporter::ImportFolder(Folder.LienzoDir, TempRoot, false), 0);
	TestEqual(TEXT("Forced scan imports everything"), FUICanvasAutoImporter::ImportFolder(Folder.LienzoDir, TempRoot, false, true), 1);

	TestEqual(TEXT("A folder without designs imports nothing"), FUICanvasAutoImporter::ImportFolder(FPaths::Combine(Folder.Root, TEXT("Nothing")), TempRoot, false), 0);
	return true;
}

/**
 * Waits for the startup scan of the auto-import, then checks that every <Project>/LienzoUI/Designs/*.json has an
 * up-to-date DA_ and a compiled WBP_ on disk in /Game/UICanvas. It never imports anything itself, so it proves the
 * auto-import did. A project without Lienzo UI designs passes with a note.
 */
DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FUICanvasVerifyProjectLienzoDesigns, FAutomationTestBase*, Test, double, StartTime);
bool FUICanvasVerifyProjectLienzoDesigns::Update()
{
	if (!FUICanvasAutoImporter::IsEnabled())
	{
		Test->AddInfo(TEXT("The Lienzo UI auto-import is turned off in Project Settings: nothing to verify."));
		return true;
	}
	if (!FUICanvasAutoImporter::HasCompletedStartupScan())
	{
		if (FPlatformTime::Seconds() - StartTime < 300.0)
		{
			return false;
		}
		Test->AddError(TEXT("The auto-import startup scan did not run within 300 seconds."));
		return true;
	}
	const FString Dir = FUICanvasAutoImporter::GetProjectLienzoDirectory();
	const TArray<FString> Files = FUICanvasAutoImporter::ListDesignFiles(Dir);
	if (Files.Num() == 0)
	{
		Test->AddInfo(FString::Printf(TEXT("No Lienzo UI designs in %s: nothing to verify."), *Dir));
		return true;
	}
	const FString Root = FUICanvasImporter::DefaultContentRoot;
	int32 Verified = 0;
	for (const FString& File : Files)
	{
		FString JsonText;
		FUICanvasDesignData Parsed;
		FString Error;
		if (!FFileHelper::LoadFileToString(JsonText, *File) || !FUICanvasLogic::ParseDesignJson(JsonText, Parsed, Error))
		{
			Test->AddError(FString::Printf(TEXT("%s does not parse: %s"), *File, *Error));
			continue;
		}
		const FString Base = FUICanvasImporter::GetDesignAssetBaseName(Parsed, File);
		const FString DesignPackage = Root / TEXT("Designs") / (TEXT("DA_") + Base);
		const FString WidgetPackage = Root / TEXT("Widgets") / (TEXT("WBP_") + Base);
		FString Reason;
		const bool bStale = FUICanvasAutoImporter::NeedsImport(File, Root, &Reason);
		Test->TestFalse(FString::Printf(TEXT("%s was auto-imported and is up to date (%s)"), *FPaths::GetCleanFilename(File), *Reason), bStale);
		Test->TestTrue(FString::Printf(TEXT("%s saved"), *DesignPackage), FPackageName::DoesPackageExist(DesignPackage));
		Test->TestTrue(FString::Printf(TEXT("%s saved"), *WidgetPackage), FPackageName::DoesPackageExist(WidgetPackage));
		const UUICanvasDesign* Design = LoadObject<UUICanvasDesign>(nullptr, *(DesignPackage + TEXT(".DA_") + Base));
		const UWidgetBlueprint* Widget = LoadObject<UWidgetBlueprint>(nullptr, *(WidgetPackage + TEXT(".WBP_") + Base));
		if (!Design || !Widget)
		{
			Test->AddError(FString::Printf(TEXT("DA_%s / WBP_%s could not be loaded"), *Base, *Base));
			continue;
		}
		Test->TestEqual(FString::Printf(TEXT("DA_%s has every element"), *Base), Design->Data.Elements.Num(), Parsed.Elements.Num());
		Test->TestNotNull(FString::Printf(TEXT("WBP_%s compiled"), *Base), Widget->GeneratedClass.Get());
		int32 MissingSprites = 0;
		for (const FUICanvasElementSpec& El : Parsed.Elements)
		{
			if (!El.Image.Source.IsEmpty() && !Design->ResolveSprite(El.Image.Source))
			{
				++MissingSprites;
				Test->AddError(FString::Printf(TEXT("DA_%s has no texture for %s"), *Base, *El.Image.Source));
			}
		}
		if (const UUICanvasWidget* CDO = Widget->GeneratedClass ? Cast<UUICanvasWidget>(Widget->GeneratedClass->GetDefaultObject()) : nullptr)
		{
			Test->TestTrue(FString::Printf(TEXT("WBP_%s references DA_%s"), *Base, *Base), CDO->Design.Get() == Design);
		}
		if (!bStale && MissingSprites == 0)
		{
			++Verified;
		}
	}
	// The end-to-end script looks for this line.
	Test->AddInfo(FString::Printf(TEXT("Lienzo UI designs verified: %d of %d"), Verified, Files.Num()));
	UE_LOG(LogTemp, Display, TEXT("Lienzo UI designs verified: %d of %d"), Verified, Files.Num());
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasAutoImportProjectTest, "Deritu.UICanvas.AutoImport.ProjectDesigns", UICanvasAutoImportTestsInternal::Flags)
bool FUICanvasAutoImportProjectTest::RunTest(const FString& Parameters)
{
	ADD_LATENT_AUTOMATION_COMMAND(FUICanvasVerifyProjectLienzoDesigns(this, FPlatformTime::Seconds()));
	return true;
}

#endif // WITH_DEV_AUTOMATION_TESTS
