// See UICanvasTutorial.h. Module dependencies: Core, CoreUObject, Engine, Slate, SlateCore,
// InputCore, ToolMenus, UnrealEd, MainFrame.
#include "UICanvasTutorial.h"

#include "Framework/Docking/TabManager.h"
#include "Framework/Application/SlateApplication.h"
#include "Widgets/Layout/SScrollBox.h"
#include "Widgets/Layout/SBorder.h"
#include "Widgets/Layout/SBox.h"
#include "Widgets/SBoxPanel.h"
#include "Widgets/Input/SButton.h"
#include "Widgets/Input/SSegmentedControl.h"
#include "Widgets/Notifications/SProgressBar.h"
#include "Widgets/Notifications/SNotificationList.h"
#include "Framework/Notifications/NotificationManager.h"
#include "Widgets/Text/STextBlock.h"
#include "Misc/ConfigCacheIni.h"
#include "Misc/MessageDialog.h"
#include "HAL/PlatformProcess.h"
#include "Styling/AppStyle.h"
#include "ToolMenus.h"
#include "Interfaces/IMainFrameModule.h"
#include "Modules/ModuleManager.h"
#include "Containers/Ticker.h"

#define LOCTEXT_NAMESPACE "UICanvasTutorial"

DEFINE_LOG_CATEGORY_STATIC(LogUICanvasTutorial, Log, All);

namespace
{
	const TCHAR* ConfigSection = TEXT("UICanvas.Tutorial");

	/** Message of the last ReportStepProblem call, until ConsumeStepProblem reads it. */
	FText& TutorialLastStepProblem()
	{
		static FText Problem;
		return Problem;
	}
}

void SUICanvasTutorialPanel::Construct(const FArguments& InArgs)
{
	ToolName = InArgs._ToolName;
	PrefsKey = InArgs._PrefsKey.IsEmpty() ? FString(TEXT("UICanvas")) : InArgs._PrefsKey;
	for (int32 L = 0; L < NumLevels; ++L)
	{
		if (InArgs._OnBuildSteps.IsBound())
		{
			Tracks[L] = InArgs._OnBuildSteps.Execute(static_cast<EUICanvasTutorialLevel>(L));
		}
		LoadProgress(L);
	}
	Level = 0;
	Current = FirstUnfinished(Level);
	RegisterActiveTimer(0.25f, FWidgetActiveTimerDelegate::CreateSP(this, &SUICanvasTutorialPanel::Poll));
	Rebuild();
}

int32 SUICanvasTutorialPanel::NumSteps(EUICanvasTutorialLevel InLevel) const
{
	return Tracks[static_cast<int32>(InLevel)].Num();
}

bool SUICanvasTutorialPanel::IsStepDone(EUICanvasTutorialLevel InLevel, int32 Index) const
{
	const TArray<bool>& Flags = Done[static_cast<int32>(InLevel)];
	return Flags.IsValidIndex(Index) && Flags[Index];
}

void SUICanvasTutorialPanel::SelectLevel(EUICanvasTutorialLevel InLevel)
{
	Level = FMath::Clamp(static_cast<int32>(InLevel), 0, NumLevels - 1);
	Current = FirstUnfinished(Level);
	Rebuild();
}

void SUICanvasTutorialPanel::ResetProgress()
{
	for (int32 L = 0; L < NumLevels; ++L)
	{
		for (bool& Flag : Done[L]) { Flag = false; }
		SaveProgress(L);
	}
	Current = 0;
	Rebuild();
}

FString SUICanvasTutorialPanel::ProgressKey(int32 InLevel) const
{
	return FString::Printf(TEXT("%s.Level%d"), *PrefsKey, InLevel);
}

void SUICanvasTutorialPanel::LoadProgress(int32 InLevel)
{
	Done[InLevel].Init(false, Tracks[InLevel].Num());
	FString Saved;
	if (GConfig && GConfig->GetString(ConfigSection, *ProgressKey(InLevel), Saved, GEditorPerProjectIni))
	{
		for (int32 i = 0; i < Done[InLevel].Num() && i < Saved.Len(); ++i)
		{
			Done[InLevel][i] = Saved[i] == TCHAR('1');
		}
	}
}

void SUICanvasTutorialPanel::SaveProgress(int32 InLevel) const
{
	if (!GConfig) { return; }
	FString Value;
	for (bool Flag : Done[InLevel]) { Value.AppendChar(Flag ? TCHAR('1') : TCHAR('0')); }
	GConfig->SetString(ConfigSection, *ProgressKey(InLevel), *Value, GEditorPerProjectIni);
	GConfig->Flush(false, GEditorPerProjectIni);
}

int32 SUICanvasTutorialPanel::FirstUnfinished(int32 InLevel) const
{
	for (int32 i = 0; i < Done[InLevel].Num(); ++i)
	{
		if (!Done[InLevel][i]) { return i; }
	}
	return FMath::Max(0, Done[InLevel].Num() - 1);
}

void SUICanvasTutorialPanel::MarkDone(int32 InLevel, int32 Index, bool bAdvance)
{
	if (!Done[InLevel].IsValidIndex(Index) || Done[InLevel][Index]) { return; }
	Done[InLevel][Index] = true;
	SaveProgress(InLevel);
	if (bAdvance && InLevel == Level && Index == Current && Current < Done[InLevel].Num() - 1)
	{
		++Current;
	}
	Rebuild();
}

EActiveTimerReturnType SUICanvasTutorialPanel::Poll(double InCurrentTime, float InDeltaTime)
{
	const TArray<FUICanvasTutorialStep>& Steps = Tracks[Level];
	if (Steps.IsValidIndex(Current) && !Done[Level][Current] && Steps[Current].IsDone && Steps[Current].IsDone())
	{
		MarkDone(Level, Current, true);
	}
	return EActiveTimerReturnType::Continue;
}

FText SUICanvasTutorialPanel::LevelName(int32 InLevel)
{
	switch (InLevel)
	{
	case 0: return LOCTEXT("Beginner", "Beginner");
	case 1: return LOCTEXT("Intermediate", "Intermediate");
	default: return LOCTEXT("Pro", "Pro");
	}
}

FText SUICanvasTutorialPanel::LevelBlurb(int32 InLevel)
{
	switch (InLevel)
	{
	case 0: return LOCTEXT("BeginnerBlurb", "New to Unreal or to this tool. Every click is explained.");
	case 1: return LOCTEXT("IntermediateBlurb", "You know Unreal. Learn the workflows and the settings that matter.");
	default: return LOCTEXT("ProBlurb", "Architecture, C++/Blueprint API, performance and automation.");
	}
}

void SUICanvasTutorialPanel::Rebuild()
{
	const TArray<bool>& Flags = Done[Level];
	int32 Completed = 0;
	for (bool Flag : Flags) { Completed += Flag ? 1 : 0; }
	const float Progress = Flags.Num() > 0 ? static_cast<float>(Completed) / Flags.Num() : 0.f;
	const bool bTrackComplete = Flags.Num() > 0 && Completed == Flags.Num();

	TSharedRef<SSegmentedControl<int32>> LevelSelector = SNew(SSegmentedControl<int32>)
		.Value(Level)
		.OnValueChanged_Lambda([this](int32 NewLevel) { SelectLevel(static_cast<EUICanvasTutorialLevel>(NewLevel)); });
	for (int32 L = 0; L < NumLevels; ++L)
	{
		LevelSelector->AddSlot(L).Text(LevelName(L));
	}

	ChildSlot
	[
		SNew(SBorder)
		.BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder"))
		.Padding(8.f)
		[
			SNew(SVerticalBox)
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 6)
			[
				SNew(STextBlock)
				.Text(FText::Format(LOCTEXT("Header", "{0} — Interactive Tutorial"), ToolName))
				.Font(FAppStyle::GetFontStyle("HeadingExtraSmall"))
			]
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 4)
			[
				LevelSelector
			]
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 4)
			[
				SNew(STextBlock).Text(LevelBlurb(Level)).ColorAndOpacity(FSlateColor::UseSubduedForeground())
			]
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 2)
			[
				SNew(SProgressBar).Percent(Progress)
			]
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 6)
			[
				SNew(STextBlock)
				.Text(bTrackComplete
					? (Level < NumLevels - 1
						? FText::Format(LOCTEXT("TrackDoneNext", "{0} / {1} steps — track complete! Ready for the {2} track?"), Completed, Flags.Num(), LevelName(Level + 1))
						: FText::Format(LOCTEXT("TrackDoneAll", "{0} / {1} steps — track complete! You know this tool inside out."), Completed, Flags.Num()))
					: FText::Format(LOCTEXT("Progress", "{0} / {1} steps"), Completed, Flags.Num()))
			]
			+ SVerticalBox::Slot().FillHeight(1.f)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().AutoWidth().Padding(0, 0, 8, 0)
				[
					SNew(SBox).WidthOverride(220.f)[ BuildStepList() ]
				]
				+ SHorizontalBox::Slot().FillWidth(1.f)
				[
					BuildStepBody()
				]
			]
		]
	];
}

TSharedRef<SWidget> SUICanvasTutorialPanel::BuildStepList()
{
	TSharedRef<SScrollBox> List = SNew(SScrollBox);
	const TArray<FUICanvasTutorialStep>& Steps = Tracks[Level];
	for (int32 i = 0; i < Steps.Num(); ++i)
	{
		const FString Mark = Done[Level][i] ? TEXT("✔") : (i == Current ? TEXT("▶") : TEXT("○"));
		List->AddSlot()
		[
			SNew(SButton)
			.ButtonStyle(FAppStyle::Get(), "SimpleButton")
			.OnClicked_Lambda([this, i]() { Current = i; Rebuild(); return FReply::Handled(); })
			[
				SNew(STextBlock)
				.Text(FText::Format(LOCTEXT("StepListItem", "{0}  {1}. {2}"), FText::FromString(Mark), i + 1, Steps[i].Title))
				.ColorAndOpacity(Done[Level][i] ? FSlateColor(FLinearColor(0.3f, 0.75f, 0.35f)) : FSlateColor::UseForeground())
				.Font(i == Current ? FAppStyle::GetFontStyle("BoldFont") : FAppStyle::GetFontStyle("NormalFont"))
			]
		];
	}
	List->AddSlot().Padding(0, 8, 0, 0)
	[
		SNew(SButton)
		.Text(LOCTEXT("Reset", "Reset progress"))
		.OnClicked_Lambda([this]()
		{
			const EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::YesNo,
				FText::Format(LOCTEXT("ResetConfirm", "Clear your progress in every {0} track?"), ToolName));
			if (Answer == EAppReturnType::Yes) { ResetProgress(); }
			return FReply::Handled();
		})
	];
	return List;
}

TSharedRef<SWidget> SUICanvasTutorialPanel::BuildStepBody()
{
	const TArray<FUICanvasTutorialStep>& Steps = Tracks[Level];
	if (!Steps.IsValidIndex(Current))
	{
		return SNew(STextBlock).Text(LOCTEXT("NoSteps", "This track has no steps yet."));
	}
	const FUICanvasTutorialStep& Step = Steps[Current];
	const bool bDone = Done[Level][Current];
	const int32 StepIndex = Current;
	const int32 StepLevel = Level;

	TSharedRef<SHorizontalBox> Actions = SNew(SHorizontalBox);
	if (Step.ShowMe)
	{
		Actions->AddSlot().AutoWidth().Padding(0, 0, 6, 0)
		[
			SNew(SButton).Text(Step.ShowMeLabel)
			.OnClicked_Lambda([this, StepLevel, StepIndex]()
			{
				if (Tracks[StepLevel].IsValidIndex(StepIndex) && Tracks[StepLevel][StepIndex].ShowMe) { Tracks[StepLevel][StepIndex].ShowMe(); }
				return FReply::Handled();
			})
		];
	}
	if (Step.DoItForMe)
	{
		Actions->AddSlot().AutoWidth().Padding(0, 0, 6, 0)
		[
			SNew(SButton).Text(Step.DoItForMeLabel)
			.OnClicked_Lambda([this, StepLevel, StepIndex]()
			{
				if (!Tracks[StepLevel].IsValidIndex(StepIndex)) { return FReply::Handled(); }
				const FUICanvasTutorialStep& S = Tracks[StepLevel][StepIndex];
				UICanvasTutorial::ConsumeStepProblem();
				if (S.DoItForMe) { S.DoItForMe(); }
				const bool bProblem = !UICanvasTutorial::ConsumeStepProblem().IsEmpty();
				if (!S.IsDone && !bProblem) { MarkDone(StepLevel, StepIndex, false); }
				return FReply::Handled();
			})
		];
	}
	if (!bDone && !Step.IsDone)
	{
		Actions->AddSlot().AutoWidth().Padding(0, 0, 6, 0)
		[
			SNew(SButton).Text(LOCTEXT("MarkDone", "Mark as done"))
			.OnClicked_Lambda([this, StepLevel, StepIndex]() { MarkDone(StepLevel, StepIndex, true); return FReply::Handled(); })
		];
	}
	if (!Step.DocsUrl.IsEmpty())
	{
		const FString Url = Step.DocsUrl;
		Actions->AddSlot().AutoWidth()
		[
			SNew(SButton).Text(LOCTEXT("Docs", "Docs"))
			.OnClicked_Lambda([Url]() { FPlatformProcess::LaunchURL(*Url, nullptr, nullptr); return FReply::Handled(); })
		];
	}

	const FText Status = bDone
		? LOCTEXT("StatusDone", "Done!")
		: (Step.IsDone ? LOCTEXT("StatusWaiting", "Waiting for you… this step completes on its own when you do it.") : FText::GetEmpty());

	return SNew(SVerticalBox)
		+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 6)
		[
			SNew(STextBlock)
			.Text(FText::Format(LOCTEXT("StepTitle", "Step {0} of {1}: {2}"), Current + 1, Steps.Num(), Step.Title))
			.Font(FAppStyle::GetFontStyle("BoldFont"))
			.AutoWrapText(true)
		]
		+ SVerticalBox::Slot().FillHeight(1.f)
		[
			SNew(SScrollBox)
			+ SScrollBox::Slot()
			[
				SNew(STextBlock).Text(Step.Body).AutoWrapText(true)
			]
			+ SScrollBox::Slot().Padding(0, 8, 0, 0)
			[
				SNew(STextBlock)
				.Visibility(Step.Tip.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
				.Text(FText::Format(LOCTEXT("Tip", "Tip: {0}"), Step.Tip))
				.ColorAndOpacity(FSlateColor::UseSubduedForeground())
				.AutoWrapText(true)
			]
		]
		+ SVerticalBox::Slot().AutoHeight().Padding(0, 6, 0, 6)
		[
			SNew(STextBlock).Text(Status).Visibility(Status.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
		]
		+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 6)
		[
			Actions
		]
		+ SVerticalBox::Slot().AutoHeight()
		[
			SNew(SHorizontalBox)
			+ SHorizontalBox::Slot().AutoWidth()
			[
				SNew(SButton).Text(LOCTEXT("Back", "◀ Back")).IsEnabled(Current > 0)
				.OnClicked_Lambda([this]() { Current = FMath::Max(0, Current - 1); Rebuild(); return FReply::Handled(); })
			]
			+ SHorizontalBox::Slot().FillWidth(1.f)
			+ SHorizontalBox::Slot().AutoWidth()
			[
				SNew(SButton).Text(LOCTEXT("Next", "Next ▶")).IsEnabled(Current < Steps.Num() - 1)
				.OnClicked_Lambda([this]()
				{
					// A step with nothing to check is done once it has been read.
					if (Tracks[Level].IsValidIndex(Current) && !Tracks[Level][Current].IsDone && !Done[Level][Current]) { MarkDone(Level, Current, false); }
					Current = FMath::Min(Tracks[Level].Num() - 1, Current + 1); Rebuild(); return FReply::Handled();
				})
			]
		];
}

namespace
{
	struct FTutorialEntry
	{
		FText ToolName;
		FString PrefsKey;
		FUICanvasBuildTutorialSteps BuildSteps;
		FDelegateHandle MenuHandle;
		FDelegateHandle MainFrameHandle;
		FTSTicker::FDelegateHandle WelcomeTicker;
	};

	TMap<FName, FTutorialEntry>& Entries()
	{
		static TMap<FName, FTutorialEntry> Map;
		return Map;
	}

	void OfferWelcomeOnce(const FName TabId, const FString& PrefsKey, FTutorialEntry& Entry)
	{
		if (IsRunningCommandlet() || GIsAutomationTesting || FApp::IsUnattended() || !GConfig) { return; }
		const FString Key = PrefsKey + TEXT(".WelcomeShown");
		bool bShown = false;
		GConfig->GetBool(ConfigSection, *Key, bShown, GEditorPerProjectIni);
		if (bShown) { return; }
		auto OpenOnce = [TabId, Key]()
		{
			if (!GConfig || !Entries().Contains(TabId)) { return; }
			GConfig->SetBool(ConfigSection, *Key, true, GEditorPerProjectIni);
			GConfig->Flush(false, GEditorPerProjectIni);
			UICanvasTutorial::Open(TabId);
		};
		IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
		if (MainFrame.IsWindowInitialized())
		{
			Entry.WelcomeTicker = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([OpenOnce](float) { OpenOnce(); return false; }), 0.5f);
		}
		else
		{
			Entry.MainFrameHandle = MainFrame.OnMainFrameCreationFinished().AddLambda([OpenOnce](TSharedPtr<SWindow>, bool) { OpenOnce(); });
		}
	}
}

void UICanvasTutorial::Register(const FName TabId, const FText& ToolName, const FString& PrefsKey, FUICanvasBuildTutorialSteps BuildSteps)
{
	FTutorialEntry& Entry = Entries().FindOrAdd(TabId);
	Entry.ToolName = ToolName;
	Entry.PrefsKey = PrefsKey;
	Entry.BuildSteps = BuildSteps;

	FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabId, FOnSpawnTab::CreateLambda([TabId](const FSpawnTabArgs&)
	{
		const FTutorialEntry* E = Entries().Find(TabId);
		return SNew(SDockTab)
			.TabRole(ETabRole::NomadTab)
			[
				E
				? StaticCastSharedRef<SWidget>(SNew(SUICanvasTutorialPanel).ToolName(E->ToolName).PrefsKey(E->PrefsKey).OnBuildSteps(E->BuildSteps))
				: StaticCastSharedRef<SWidget>(SNew(STextBlock).Text(LOCTEXT("Missing", "Tutorial not available.")))
			];
	}))
	.SetDisplayName(FText::Format(LOCTEXT("TabTitle", "{0} Tutorial"), ToolName))
	.SetMenuType(ETabSpawnerMenuType::Hidden);

	Entry.MenuHandle = UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([TabId, ToolName]()
	{
		FToolMenuOwnerScoped OwnerScoped(TabId);
		UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
		FToolMenuSection& Section = Menu->FindOrAddSection(TabId, ToolName);
		Section.AddMenuEntry(
			FName(*(TabId.ToString() + TEXT(".Open"))),
			FText::Format(LOCTEXT("MenuLabel", "{0}: Interactive Tutorial"), ToolName),
			FText::Format(LOCTEXT("MenuTooltip", "Open the {0} tutorial (Beginner, Intermediate and Pro tracks)."), ToolName),
			FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Help"),
			FUIAction(FExecuteAction::CreateLambda([TabId]() { UICanvasTutorial::Open(TabId); })));
	}));

	OfferWelcomeOnce(TabId, PrefsKey, Entry);
}

void UICanvasTutorial::Unregister(const FName TabId)
{
	if (FTutorialEntry* Entry = Entries().Find(TabId))
	{
		UToolMenus::UnRegisterStartupCallback(Entry->MenuHandle);
		if (Entry->WelcomeTicker.IsValid())
		{
			FTSTicker::GetCoreTicker().RemoveTicker(Entry->WelcomeTicker);
		}
		if (Entry->MainFrameHandle.IsValid())
		{
			if (IMainFrameModule* MainFrame = FModuleManager::GetModulePtr<IMainFrameModule>("MainFrame"))
			{
				MainFrame->OnMainFrameCreationFinished().Remove(Entry->MainFrameHandle);
			}
		}
	}
	if (UToolMenus* Menus = UToolMenus::TryGet())
	{
		Menus->UnregisterOwner(FToolMenuOwner(TabId));
	}
	if (FSlateApplication::IsInitialized())
	{
		FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabId);
	}
	Entries().Remove(TabId);
}

void UICanvasTutorial::Open(const FName TabId)
{
	if (FSlateApplication::IsInitialized())
	{
		FGlobalTabmanager::Get()->TryInvokeTab(TabId);
	}
}

void UICanvasTutorial::ReportStepProblem(const FText& Message)
{
	TutorialLastStepProblem() = Message;
	UE_LOG(LogUICanvasTutorial, Display, TEXT("%s"), *Message.ToString());
	if (FSlateApplication::IsInitialized())
	{
		FNotificationInfo Info(Message);
		Info.ExpireDuration = 6.f;
		if (TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info))
		{
			Item->SetCompletionState(SNotificationItem::CS_Fail);
		}
	}
}

FText UICanvasTutorial::ConsumeStepProblem()
{
	const FText Problem = TutorialLastStepProblem();
	TutorialLastStepProblem() = FText::GetEmpty();
	return Problem;
}

#undef LOCTEXT_NAMESPACE
