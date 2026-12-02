#pragma once

#include "CoreMinimal.h"
#include "Logic/UICanvasTypes.h"

class UFont;
class UUICanvasDesign;
class UWidgetBlueprint;
class UTexture2D;

/** Outcome of importing one UI Canvas JSON file into Unreal assets. */
struct FUICanvasImportResult
{
	bool bSuccess = false;
	FString ErrorMessage;
	FString SourceJsonPath;
	TObjectPtr<UUICanvasDesign> DesignAsset = nullptr;
	TObjectPtr<UWidgetBlueprint> WidgetBlueprint = nullptr;
	int32 ImportedSpriteCount = 0;
	int32 GeneratedGradientCount = 0;
	int32 ImportedFontCount = 0;
	int32 ElementCount = 0;
};

/**
 * Editor importer for UI Canvas JSON designs (editor-gui/ugui/2).
 * Imports referenced PNG sprites and diagonal gradients as UTexture2D assets,
 * creates/updates a UUICanvasDesign data asset (DA_<ClassName>), and builds/updates
 * an editable UMG Widget Blueprint (WBP_<ClassName>) parented to UUICanvasWidget.
 */
struct FUICanvasImporter
{
	static const FString DefaultContentRoot;

	/** Returns the absolute path to the plugin's bundled Resources/Samples/Designs directory. */
	static FString GetBundledSamplesDirectory();

	/** Returns the absolute paths of all bundled sample .json files sorted alphabetically. */
	static TArray<FString> ListBundledSampleFiles();

	/** Opens a native file dialog and imports the chosen .json design into /Game/UICanvas/. */
	static bool ImportDesignWithDialog();

	/**
	 * Imports a single JSON design file into ContentRoot (default "/Game/UICanvas").
	 * When bSavePackages is true, saves created/updated .uasset packages to disk.
	 */
	static FUICanvasImportResult ImportDesignFile(
		const FString& JsonFilePath,
		const FString& ContentRoot = DefaultContentRoot,
		bool bSavePackages = true);

	/** Imports one of the plugin's bundled sample files by filename (e.g. "MenuPrincipal.json"). */
	static FUICanvasImportResult ImportBundledSample(
		const FString& SampleFileName,
		const FString& ContentRoot = DefaultContentRoot,
		bool bSavePackages = true);

	/** Imports all bundled sample designs from Resources/Samples/Designs/. */
	static int32 ImportAllBundledSamples(const FString& ContentRoot = DefaultContentRoot);

	/** Re-imports every UUICanvasDesign asset in the project whose SourceFilePath exists on disk. */
	static int32 RebuildAllImportedDesigns();

	/** Returns all UUICanvasDesign assets currently indexed by the AssetRegistry. */
	static TArray<UUICanvasDesign*> FindAllImportedDesigns();

	/** Finds an imported UUICanvasDesign by its Canvas.ClassName (or asset name). */
	static UUICanvasDesign* FindImportedDesignByClassName(const FString& ClassName);

	/** Finds the generated UWidgetBlueprint corresponding to ClassName in ContentRoot. */
	static UWidgetBlueprint* FindGeneratedWidgetBlueprint(const FString& ClassName, const FString& ContentRoot = DefaultContentRoot);

	/** Opens an asset (such as a UWidgetBlueprint or UUICanvasDesign) in its Unreal editor tab. */
	static bool OpenAssetInEditor(UObject* Asset);

	/** Syncs the Content Browser to the given asset. */
	static void SyncContentBrowserToAsset(UObject* Asset);

	/**
	 * Writes C++ ViewBase (.h/.cpp, always overwritten) and View (.h/.cpp, created once) stubs
	 * for a design into OutputDirectory, mirroring Unity's generated View scripts.
	 */
	static bool ExportViewCppStubs(const UUICanvasDesign* Design, const FString& OutputDirectory, TArray<FString>& OutWrittenFiles);

	/** Opens Session Frontend so the user can run the Deritu.UICanvas.* automation tests. */
	static void OpenSessionFrontend();

	/** Base asset name of a design (sanitized Canvas.ClassName, else the JSON file name): assets are DA_<Name> and WBP_<Name>. */
	static FString GetDesignAssetBaseName(const FUICanvasDesignData& Parsed, const FString& JsonFilePath);

	/**
	 * Font file of a design font family: "<Family>.ttf|.otf|.ttc" in "<json folder>/../Fonts", "<json folder>/Fonts"
	 * or "<ProjectDir>/LienzoUI/Fonts". Empty when none exists.
	 */
	static FString ResolveFontFileOnDisk(const FString& Family, const FString& BaseDir);

	/** Newest modification time (UTC) of the JSON file and of every picture and font file the design uses. */
	static FDateTime GetNewestSourceTimestamp(const FString& JsonFilePath, const FUICanvasDesignData& Parsed);

private:
	static UTexture2D* CreateOrUpdateTextureAsset(
		const FString& PackagePath,
		const FString& AssetName,
		int32 Width,
		int32 Height,
		const TArray<FColor>& Pixels,
		bool bPixelArt,
		bool bSavePackage);

	static bool SaveAssetPackage(UObject* Asset);

	/** Creates or updates FF_<Name> (font face) and F_<Name> (runtime font) from a .ttf / .otf / .ttc file. */
	static UFont* CreateOrUpdateFontAsset(const FString& PackagePath, const FString& BaseName, const FString& FontFilePath, bool bSavePackages);
};
