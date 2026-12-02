#include "UICanvasAutoImporter.h"

#include "AssetRegistry/AssetRegistryModule.h"
#include "DirectoryWatcherModule.h"
#include "Editor.h"
#include "HAL/FileManager.h"
#include "IDirectoryWatcher.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/FileHelper.h"
#include "Misc/PackageName.h"
#include "Misc/Paths.h"
#include "Modules/ModuleManager.h"
#include "UICanvasDesign.h"
#include "UICanvasImporter.h"
#include "UICanvasLog.h"
#include "UICanvasSettings.h"
#include "WidgetBlueprint.h"

const TCHAR* FUICanvasAutoImporter::LienzoFolderName = TEXT("LienzoUI");
bool FUICanvasAutoImporter::bStartupScanCompleted = false;

namespace UICanvasAutoImporterInternal
{
	/** Seconds without new changes before a scan (Lienzo UI writes pictures and fonts first and the design last). */
	constexpr double DebounceSeconds = 0.75;
	/** How often the startup scan / watcher registration is retried while the folder or the asset registry is not ready. */
	constexpr double WatcherCheckSeconds = 2.0;

	FString NormalizePath(const FString& Path)
	{
		FString Full = FPaths::ConvertRelativePathToFull(Path);
		FPaths::NormalizeFilename(Full);
		FPaths::CollapseRelativeDirectories(Full);
		return Full;
	}

	/** In memory (e.g. /Temp packages of the tests) or on disk. */
	template <typename T>
	T* FindOrLoadAsset(const FString& PackageName, const FString& AssetName)
	{
		const FString ObjectPath = PackageName + TEXT(".") + AssetName;
		if (T* Found = FindObject<T>(nullptr, *ObjectPath))
		{
			return Found;
		}
		if (!FPackageName::IsValidLongPackageName(PackageName) || !FPackageName::DoesPackageExist(PackageName))
		{
			return nullptr;
		}
		return LoadObject<T>(nullptr, *ObjectPath, nullptr, LOAD_NoWarn | LOAD_Quiet);
	}

	bool IsRelevantChange(const FString& File, const FString& LienzoDir)
	{
		const FString Path = NormalizePath(File);
		if (!Path.StartsWith(LienzoDir + TEXT("/")))
		{
			return false;
		}
		const FString Rel = Path.RightChop(LienzoDir.Len() + 1);
		const FString Ext = FPaths::GetExtension(Path).ToLower();
		if (Rel.StartsWith(TEXT("Designs/")))
		{
			return Ext == TEXT("json");
		}
		if (Rel.StartsWith(TEXT("Sprites/")))
		{
			return Ext == TEXT("png") || Ext == TEXT("jpg") || Ext == TEXT("jpeg") || Ext == TEXT("gif") || Ext == TEXT("webp") || Ext == TEXT("bmp");
		}
		if (Rel.StartsWith(TEXT("Fonts/")))
		{
			return Ext == TEXT("ttf") || Ext == TEXT("otf") || Ext == TEXT("ttc");
		}
		// The folders themselves (created / renamed).
		return Rel == TEXT("Designs") || Rel == TEXT("Sprites") || Rel == TEXT("Fonts");
	}
}

FString FUICanvasAutoImporter::GetProjectLienzoDirectory()
{
	return UICanvasAutoImporterInternal::NormalizePath(FPaths::Combine(FPaths::ProjectDir(), LienzoFolderName));
}

bool FUICanvasAutoImporter::IsEnabled()
{
	const UUICanvasSettings* Settings = GetDefault<UUICanvasSettings>();
	return Settings && Settings->bAutoImportLienzoDesigns;
}

TArray<FString> FUICanvasAutoImporter::ListDesignFiles(const FString& LienzoDir)
{
	TArray<FString> Files;
	const FString DesignsDir = FPaths::Combine(LienzoDir, TEXT("Designs"));
	if (!FPaths::DirectoryExists(DesignsDir))
	{
		return Files;
	}
	TArray<FString> Names;
	IFileManager::Get().FindFiles(Names, *FPaths::Combine(DesignsDir, TEXT("*.json")), true, false);
	Names.Sort();
	for (const FString& Name : Names)
	{
		Files.Add(FPaths::Combine(DesignsDir, Name));
	}
	return Files;
}

bool FUICanvasAutoImporter::NeedsImport(const FString& JsonFilePath, const FString& ContentRoot, FString* OutReason)
{
	auto Because = [OutReason](const TCHAR* Reason)
	{
		if (OutReason)
		{
			*OutReason = Reason;
		}
		return true;
	};

	FString JsonText;
	FUICanvasDesignData Parsed;
	FString Error;
	if (!FFileHelper::LoadFileToString(JsonText, *JsonFilePath) || !FUICanvasLogic::ParseDesignJson(JsonText, Parsed, Error))
	{
		// The import reports the error.
		return Because(TEXT("unreadable"));
	}
	const FString BaseName = FUICanvasImporter::GetDesignAssetBaseName(Parsed, JsonFilePath);
	const FString DesignAssetName = TEXT("DA_") + BaseName;
	const FString WidgetAssetName = TEXT("WBP_") + BaseName;
	const UUICanvasDesign* Design = UICanvasAutoImporterInternal::FindOrLoadAsset<UUICanvasDesign>(ContentRoot / TEXT("Designs") / DesignAssetName, DesignAssetName);
	if (!Design)
	{
		return Because(TEXT("new"));
	}
	if (!UICanvasAutoImporterInternal::FindOrLoadAsset<UWidgetBlueprint>(ContentRoot / TEXT("Widgets") / WidgetAssetName, WidgetAssetName))
	{
		return Because(TEXT("widget blueprint missing"));
	}
	if (UICanvasAutoImporterInternal::NormalizePath(Design->SourceFilePath) != UICanvasAutoImporterInternal::NormalizePath(JsonFilePath))
	{
		return Because(TEXT("imported from another file"));
	}
	if (FUICanvasImporter::GetNewestSourceTimestamp(JsonFilePath, Parsed) > Design->SourceTimestamp)
	{
		return Because(TEXT("changed"));
	}
	if (OutReason)
	{
		*OutReason = TEXT("up to date");
	}
	return false;
}

int32 FUICanvasAutoImporter::ImportFolder(const FString& LienzoDir, const FString& ContentRoot, bool bSavePackages, bool bForce, TArray<FString>* OutImported)
{
	int32 Count = 0;
	for (const FString& File : ListDesignFiles(LienzoDir))
	{
		FString Reason = TEXT("forced");
		if (!bForce && !NeedsImport(File, ContentRoot, &Reason))
		{
			continue;
		}
		const FUICanvasImportResult Res = FUICanvasImporter::ImportDesignFile(File, ContentRoot, bSavePackages);
		if (Res.bSuccess)
		{
			++Count;
			if (OutImported)
			{
				OutImported->Add(File);
			}
			UE_LOG(LogUICanvas, Log, TEXT("Lienzo UI auto-import: %s (%s)."), *FPaths::GetCleanFilename(File), *Reason);
		}
		else
		{
			UE_LOG(LogUICanvas, Error, TEXT("Lienzo UI auto-import failed for %s: %s"), *File, *Res.ErrorMessage);
		}
	}
	return Count;
}

void FUICanvasAutoImporter::Start()
{
	if (IsRunningCommandlet())
	{
		return;
	}
	TickerHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FUICanvasAutoImporter::Tick), 0.25f);
	if (UUICanvasSettings* Settings = GetMutableDefault<UUICanvasSettings>())
	{
		SettingsChangedHandle = Settings->OnSettingChanged().AddLambda([this](UObject*, FPropertyChangedEvent&) { OnSettingsChanged(); });
	}
}

void FUICanvasAutoImporter::Stop()
{
	if (TickerHandle.IsValid())
	{
		FTSTicker::GetCoreTicker().RemoveTicker(TickerHandle);
		TickerHandle.Reset();
	}
	if (SettingsChangedHandle.IsValid())
	{
		if (UObjectInitialized())
		{
			if (UUICanvasSettings* Settings = GetMutableDefault<UUICanvasSettings>())
			{
				Settings->OnSettingChanged().Remove(SettingsChangedHandle);
			}
		}
		SettingsChangedHandle.Reset();
	}
	UnregisterWatcher();
}

int32 FUICanvasAutoImporter::ImportNow(bool bForce)
{
	const int32 Count = ImportFolder(GetProjectLienzoDirectory(), FUICanvasImporter::DefaultContentRoot, true, bForce);
	UE_LOG(LogUICanvas, Log, TEXT("Lienzo UI: imported %d design(s) from %s."), Count, *GetProjectLienzoDirectory());
	return Count;
}

void FUICanvasAutoImporter::OnSettingsChanged()
{
	if (IsEnabled())
	{
		// Turned back on: catch up with what changed meanwhile.
		bPendingScan = true;
		LastChangeTime = 0.0;
	}
	else
	{
		bPendingScan = false;
		UnregisterWatcher();
	}
}

void FUICanvasAutoImporter::UpdateWatcher()
{
	const FString Dir = GetProjectLienzoDirectory();
	if (!WatcherHandle.IsValid() || WatchedDirectory != Dir)
	{
		UnregisterWatcher();
		if (!FPaths::DirectoryExists(Dir))
		{
			return;
		}
		FDirectoryWatcherModule& Module = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
		if (IDirectoryWatcher* Watcher = Module.Get())
		{
			if (Watcher->RegisterDirectoryChangedCallback_Handle(
				Dir,
				IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FUICanvasAutoImporter::OnDirectoryChanged),
				WatcherHandle,
				IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges))
			{
				WatchedDirectory = Dir;
				// The folder may have appeared (first export) after the startup scan.
				bPendingScan = true;
			}
		}
	}
	else if (!FPaths::DirectoryExists(Dir))
	{
		UnregisterWatcher();
	}
}

void FUICanvasAutoImporter::UnregisterWatcher()
{
	if (WatcherHandle.IsValid())
	{
		if (FDirectoryWatcherModule* Module = FModuleManager::GetModulePtr<FDirectoryWatcherModule>(TEXT("DirectoryWatcher")))
		{
			if (IDirectoryWatcher* Watcher = Module->Get())
			{
				Watcher->UnregisterDirectoryChangedCallback_Handle(WatchedDirectory, WatcherHandle);
			}
		}
	}
	WatcherHandle.Reset();
	WatchedDirectory.Reset();
}

void FUICanvasAutoImporter::OnDirectoryChanged(const TArray<FFileChangeData>& Changes)
{
	for (const FFileChangeData& Change : Changes)
	{
		if (UICanvasAutoImporterInternal::IsRelevantChange(Change.Filename, WatchedDirectory))
		{
			bPendingScan = true;
			LastChangeTime = FPlatformTime::Seconds();
			return;
		}
	}
}

bool FUICanvasAutoImporter::Tick(float DeltaTime)
{
	if (!GEditor || !IsEnabled())
	{
		return true;
	}
	const double Now = FPlatformTime::Seconds();
	if (Now >= NextWatcherCheckTime)
	{
		NextWatcherCheckTime = Now + UICanvasAutoImporterInternal::WatcherCheckSeconds;
		UpdateWatcher();
	}
	// Wait for the asset registry (existing DA_ / WBP_ must be known) and never import during Play In Editor.
	const FAssetRegistryModule& Registry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
	if (Registry.Get().IsLoadingAssets() || GEditor->IsPlaySessionInProgress())
	{
		return true;
	}
	const bool bStartup = !bStartupScanDone;
	if (!bStartup && !(bPendingScan && Now - LastChangeTime >= UICanvasAutoImporterInternal::DebounceSeconds))
	{
		return true;
	}
	bStartupScanDone = true;
	bPendingScan = false;
	const FString Dir = GetProjectLienzoDirectory();
	if (FPaths::DirectoryExists(Dir))
	{
		TArray<FString> Imported;
		ImportFolder(Dir, FUICanvasImporter::DefaultContentRoot, true, false, &Imported);
		if (Imported.Num() > 0)
		{
			UE_LOG(LogUICanvas, Display, TEXT("Lienzo UI auto-import: %d design(s) imported from %s."), Imported.Num(), *Dir);
		}
	}
	bStartupScanCompleted = true;
	return true;
}
