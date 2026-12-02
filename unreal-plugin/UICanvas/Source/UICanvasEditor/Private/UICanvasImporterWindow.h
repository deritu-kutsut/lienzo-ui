#pragma once

#include "CoreMinimal.h"
#include "Widgets/SCompoundWidget.h"

class UUICanvasDesign;
class UUICanvasWidget;
class UWorld;
class SBox;
class STextBlock;

/** Nomad Slate window for browsing, importing, rebuilding, and live-previewing UI Canvas designs. */
class SUICanvasImporterWindow : public SCompoundWidget
{
public:
	SLATE_BEGIN_ARGS(SUICanvasImporterWindow) {}
	SLATE_END_ARGS()

	void Construct(const FArguments& InArgs);
	virtual ~SUICanvasImporterWindow() override;

	/** Refreshes the list of bundled samples and imported design assets. */
	void RefreshLists();

	/** Builds a live interactive UMG preview from a JSON file on disk. */
	void PreviewJsonFile(const FString& JsonFilePath);

	/** Builds a live interactive UMG preview from an imported UUICanvasDesign asset. */
	void PreviewDesignAsset(UUICanvasDesign* Design);

private:
	void RebuildContent();
	TSharedRef<SWidget> BuildLeftList();
	TSharedRef<SWidget> BuildRightPane();
	void ClearPreview();
	void SetStatusMessage(const FString& Message);
	/** Drops the live preview when the level it was created in goes away (otherwise the old level leaks). */
	void HandleWorldCleanup(UWorld* World, bool bSessionEnded, bool bCleanupResources);

	TArray<FString> SampleFiles;
	TArray<TWeakObjectPtr<UUICanvasDesign>> ImportedDesigns;
	TStrongObjectPtr<UUICanvasWidget> PreviewWidget;
	FString SelectedSummary;
	FString StatusMessage;
	FDelegateHandle WorldCleanupHandle;
};

namespace UICanvasImporterWindow
{
	extern const FName TabId;
	void Register();
	void Unregister();
	void Open();
	bool IsOpen();
}
