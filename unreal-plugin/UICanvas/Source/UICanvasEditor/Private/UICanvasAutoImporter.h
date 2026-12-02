#pragma once

#include "CoreMinimal.h"
#include "Containers/Ticker.h"

struct FFileChangeData;

/**
 * Auto-import of Lienzo UI exports, like Unity's importer: Lienzo UI writes <Project>/LienzoUI/Designs/<Class>.json,
 * LienzoUI/Sprites/* and LienzoUI/Fonts/*; every design that is new, or whose JSON / pictures / fonts are newer than its
 * imported DA_<Class>, is (re)imported into /Game/UICanvas (WBP_<Class> + DA_<Class>). Runs on editor startup (once
 * the asset registry has loaded) and when the folder changes (DirectoryWatcher, debounced). Turned off in
 * Project Settings > Plugins > UI Canvas.
 */
class FUICanvasAutoImporter
{
public:
	/** Name of the folder next to the .uproject that Lienzo UI exports to. */
	static const TCHAR* LienzoFolderName;

	/** Absolute path of <ProjectDir>/LienzoUI. */
	static FString GetProjectLienzoDirectory();

	/** Whether the auto-import is on (Project Settings). */
	static bool IsEnabled();

	/** Absolute paths of <LienzoDir>/Designs/*.json, sorted. */
	static TArray<FString> ListDesignFiles(const FString& LienzoDir);

	/**
	 * True when the design in JsonFilePath has to be imported into ContentRoot: DA_ / WBP_ missing, imported from
	 * another file, or the JSON (or a picture / font it uses) is newer than the import. OutReason says why.
	 */
	static bool NeedsImport(const FString& JsonFilePath, const FString& ContentRoot, FString* OutReason = nullptr);

	/** Imports the designs of LienzoDir that need it (all of them with bForce). Returns how many were imported. */
	static int32 ImportFolder(const FString& LienzoDir, const FString& ContentRoot, bool bSavePackages, bool bForce = false, TArray<FString>* OutImported = nullptr);

	/** Starts the startup scan + DirectoryWatcher (editor module startup). */
	void Start();

	/** Stops watching (editor module shutdown). */
	void Stop();

	/** Imports the project's Lienzo UI designs now (menu entry); bForce re-imports even the ones that are up to date. */
	static int32 ImportNow(bool bForce);

	/** True once the startup scan has run in this editor session (the asset registry had finished loading). */
	static bool HasCompletedStartupScan() { return bStartupScanCompleted; }

private:
	bool Tick(float DeltaTime);
	void UpdateWatcher();
	void UnregisterWatcher();
	void OnDirectoryChanged(const TArray<FFileChangeData>& Changes);
	void OnSettingsChanged();

	static bool bStartupScanCompleted;

	FTSTicker::FDelegateHandle TickerHandle;
	FDelegateHandle WatcherHandle;
	FDelegateHandle SettingsChangedHandle;
	FString WatchedDirectory;
	bool bStartupScanDone = false;
	bool bPendingScan = false;
	double LastChangeTime = 0.0;
	double NextWatcherCheckTime = 0.0;
};
