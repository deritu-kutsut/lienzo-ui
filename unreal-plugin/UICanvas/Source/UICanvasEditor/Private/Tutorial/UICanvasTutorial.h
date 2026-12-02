// Interactive in-editor tutorial framework shared by every Unreal port in this repo.
// Each plugin ships its own copy: copy UICanvasTutorial.h/.cpp into
// Source/<Tool>Editor/Private/Tutorial/, rename the files and replace UICanvas with the tool's
// prefix (for example SkyWeather). Module dependencies: Core, CoreUObject, Engine, Slate, SlateCore,
// InputCore, ToolMenus, UnrealEd, Projects.
#pragma once

#include "CoreMinimal.h"
#include "Widgets/SCompoundWidget.h"
#include "Widgets/Docking/SDockTab.h"

/** Who a tutorial track is written for. */
enum class EUICanvasTutorialLevel : uint8
{
	Beginner = 0,
	Intermediate = 1,
	Pro = 2
};

/** One step of a tutorial track. */
struct FUICanvasTutorialStep
{
	/** Short title shown in the step list. */
	FText Title;
	/** Main explanation. */
	FText Body;
	/** Optional extra tip. */
	FText Tip;
	/** Optional check polled a few times per second; when it returns true the step is complete. Must be cheap and must not modify anything. */
	TFunction<bool()> IsDone;
	/** Optional action that performs the step for the user. */
	TFunction<void()> DoItForMe;
	/** Optional action that points the user at something (opens a window, selects an actor...). */
	TFunction<void()> ShowMe;
	FText DoItForMeLabel = NSLOCTEXT("UICanvasTutorial", "DoItForMe", "Do it for me");
	FText ShowMeLabel = NSLOCTEXT("UICanvasTutorial", "ShowMe", "Show me");
	/** Optional documentation link. */
	FString DocsUrl;
};

/** Builds the steps of one track. */
DECLARE_DELEGATE_RetVal_OneParam(TArray<FUICanvasTutorialStep>, FUICanvasBuildTutorialSteps, EUICanvasTutorialLevel);

/** Tutorial panel: level selector, progress, step list, auto-detected completion and saved progress. */
class SUICanvasTutorialPanel : public SCompoundWidget
{
public:
	SLATE_BEGIN_ARGS(SUICanvasTutorialPanel) {}
		/** Display name of the tool, for example "Sky & Weather". */
		SLATE_ARGUMENT(FText, ToolName)
		/** Unique key used to store progress, for example "SkyWeather". */
		SLATE_ARGUMENT(FString, PrefsKey)
		SLATE_EVENT(FUICanvasBuildTutorialSteps, OnBuildSteps)
	SLATE_END_ARGS()

	void Construct(const FArguments& InArgs);

	/** Number of steps in a track. */
	int32 NumSteps(EUICanvasTutorialLevel InLevel) const;
	/** True when the given step has been completed. */
	bool IsStepDone(EUICanvasTutorialLevel InLevel, int32 Index) const;
	/** Switches track and jumps to the first unfinished step. */
	void SelectLevel(EUICanvasTutorialLevel InLevel);
	/** Clears the saved progress of every track. */
	void ResetProgress();

private:
	static constexpr int32 NumLevels = 3;

	EActiveTimerReturnType Poll(double InCurrentTime, float InDeltaTime);
	void Rebuild();
	void MarkDone(int32 InLevel, int32 Index, bool bAdvance);
	void LoadProgress(int32 InLevel);
	void SaveProgress(int32 InLevel) const;
	FString ProgressKey(int32 InLevel) const;
	int32 FirstUnfinished(int32 InLevel) const;
	TSharedRef<SWidget> BuildStepList();
	TSharedRef<SWidget> BuildStepBody();
	static FText LevelName(int32 InLevel);
	static FText LevelBlurb(int32 InLevel);

	FText ToolName;
	FString PrefsKey;
	TArray<FUICanvasTutorialStep> Tracks[NumLevels];
	TArray<bool> Done[NumLevels];
	int32 Level = 0;
	int32 Current = 0;
};

/** Registers a nomad tab "<ToolName> Tutorial" and a "Tools > <ToolName> > Interactive Tutorial" menu entry. */
namespace UICanvasTutorial
{
	/** Call from the editor module's StartupModule. */
	void Register(const FName TabId, const FText& ToolName, const FString& PrefsKey, FUICanvasBuildTutorialSteps BuildSteps);
	/** Call from the editor module's ShutdownModule. */
	void Unregister(const FName TabId);
	/** Opens (or focuses) the tutorial tab. */
	void Open(const FName TabId);
	/**
	 * Call from a step's DoItForMe when it cannot do its job yet (for example it needs something an earlier
	 * step creates): shows Message to the user as an error notification and logs it. The panel then does not
	 * mark the step as done, and the walkthrough tests report the step as "needs earlier setup".
	 */
	void ReportStepProblem(const FText& Message);
	/** Returns the message of the last ReportStepProblem call and forgets it (empty when there was none). */
	FText ConsumeStepProblem();
}
