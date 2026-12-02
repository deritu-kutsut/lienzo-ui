#include "UICanvasImporterWindow.h"

#include "DesktopPlatformModule.h"
#include "Editor.h"
#include "Engine/World.h"
#include "Framework/Application/SlateApplication.h"
#include "Framework/Docking/TabManager.h"
#include "IDesktopPlatform.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Styling/AppStyle.h"
#include "UICanvasDesign.h"
#include "UICanvasImporter.h"
#include "UICanvasWidget.h"
#include "WidgetBlueprint.h"
#include "Widgets/Docking/SDockTab.h"
#include "Widgets/Input/SButton.h"
#include "Widgets/Layout/SBorder.h"
#include "Widgets/Layout/SBox.h"
#include "Widgets/Layout/SScaleBox.h"
#include "Widgets/Layout/SScrollBox.h"
#include "Widgets/SBoxPanel.h"
#include "Widgets/Text/STextBlock.h"

#define LOCTEXT_NAMESPACE "UICanvasImporterWindow"

const FName UICanvasImporterWindow::TabId(TEXT("UICanvasImporterWindow"));

void SUICanvasImporterWindow::Construct(const FArguments& InArgs)
{
	StatusMessage = TEXT("Select a bundled sample or import any UI Canvas .json design.");
	WorldCleanupHandle = FWorldDelegates::OnWorldCleanup.AddSP(this, &SUICanvasImporterWindow::HandleWorldCleanup);
	RefreshLists();
	if (SampleFiles.Num() > 0)
	{
		PreviewJsonFile(SampleFiles[0]);
	}
	else
	{
		RebuildContent();
	}
}

SUICanvasImporterWindow::~SUICanvasImporterWindow()
{
	FWorldDelegates::OnWorldCleanup.Remove(WorldCleanupHandle);
	ClearPreview();
}

void SUICanvasImporterWindow::HandleWorldCleanup(UWorld* World, bool /*bSessionEnded*/, bool /*bCleanupResources*/)
{
	// The preview widget lives in the editor level: when that level is closed (new or loaded map), let it go.
	if (PreviewWidget.IsValid() && World && PreviewWidget->GetWorld() == World)
	{
		ClearPreview();
		SelectedSummary.Reset();
		SetStatusMessage(TEXT("The level changed: pick a sample or a design to preview it again."));
	}
}

void SUICanvasImporterWindow::ClearPreview()
{
	PreviewWidget.Reset();
}

void SUICanvasImporterWindow::SetStatusMessage(const FString& Message)
{
	StatusMessage = Message;
	RebuildContent();
}

void SUICanvasImporterWindow::RefreshLists()
{
	SampleFiles = FUICanvasImporter::ListBundledSampleFiles();
	ImportedDesigns.Reset();
	for (UUICanvasDesign* Design : FUICanvasImporter::FindAllImportedDesigns())
	{
		if (Design)
		{
			ImportedDesigns.Add(Design);
		}
	}
}

void SUICanvasImporterWindow::PreviewJsonFile(const FString& JsonFilePath)
{
	ClearPreview();
	UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
	if (!World)
	{
		SetStatusMessage(TEXT("No editor world available for live preview."));
		return;
	}
	FString JsonText;
	if (!FFileHelper::LoadFileToString(JsonText, *JsonFilePath))
	{
		SetStatusMessage(FString::Printf(TEXT("Could not read %s"), *JsonFilePath));
		return;
	}
	FUICanvasDesignData Parsed;
	FString Err;
	if (!FUICanvasLogic::ParseDesignJson(JsonText, Parsed, Err))
	{
		SetStatusMessage(FString::Printf(TEXT("Parse error: %s"), *Err));
		return;
	}

	UUICanvasWidget* Widget = CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
	if (!Widget || !Widget->BuildFromJson(JsonText, FPaths::GetPath(JsonFilePath)))
	{
		SetStatusMessage(TEXT("Failed to build UMG preview widget."));
		return;
	}

	PreviewWidget.Reset(Widget);
	SelectedSummary = FString::Printf(
		TEXT("%s (%s) — %.0fx%.0f, %d elements%s"),
		*Parsed.Canvas.Name,
		*Parsed.Canvas.ClassName,
		Parsed.Canvas.ReferenceResolution.X,
		Parsed.Canvas.ReferenceResolution.Y,
		Parsed.Elements.Num(),
		Parsed.Canvas.bPixelArt ? TEXT(", Pixel Art") : TEXT(""));
	StatusMessage = FString::Printf(TEXT("Live previewing %s (buttons and controls are interactive)."), *FPaths::GetCleanFilename(JsonFilePath));
	RebuildContent();
}

void SUICanvasImporterWindow::PreviewDesignAsset(UUICanvasDesign* Design)
{
	if (!Design)
	{
		return;
	}
	ClearPreview();
	UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
	if (!World)
	{
		SetStatusMessage(TEXT("No editor world available for live preview."));
		return;
	}

	UUICanvasWidget* Widget = CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
	if (!Widget || !Widget->BuildFromDesign(Design))
	{
		SetStatusMessage(TEXT("Failed to build UMG preview widget from design asset."));
		return;
	}

	PreviewWidget.Reset(Widget);
	SelectedSummary = FString::Printf(
		TEXT("%s (%s) — %.0fx%.0f, %d elements, %d sprites%s"),
		*Design->Data.Canvas.Name,
		*Design->Data.Canvas.ClassName,
		Design->Data.Canvas.ReferenceResolution.X,
		Design->Data.Canvas.ReferenceResolution.Y,
		Design->Data.Elements.Num(),
		Design->Sprites.Num(),
		Design->Data.Canvas.bPixelArt ? TEXT(", Pixel Art") : TEXT(""));
	StatusMessage = FString::Printf(TEXT("Live previewing imported asset %s."), *Design->GetName());
	RebuildContent();
}

void SUICanvasImporterWindow::RebuildContent()
{
	ChildSlot
	[
		SNew(SBorder)
		.BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder"))
		.Padding(8.0f)
		[
			SNew(SVerticalBox)
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 8)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().AutoWidth().Padding(0, 0, 6, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("ImportJsonBtn", "Import Design JSON..."))
					.OnClicked_Lambda([this]()
					{
						if (FUICanvasImporter::ImportDesignWithDialog())
						{
							RefreshLists();
							SetStatusMessage(TEXT("Imported design(s) into /Game/UICanvas/."));
						}
						return FReply::Handled();
					})
				]
				+ SHorizontalBox::Slot().AutoWidth().Padding(0, 0, 6, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("ImportAllBtn", "Import All Bundled Samples"))
					.OnClicked_Lambda([this]()
					{
						const int32 Count = FUICanvasImporter::ImportAllBundledSamples();
						RefreshLists();
						SetStatusMessage(FString::Printf(TEXT("Imported %d bundled sample design(s) into /Game/UICanvas/."), Count));
						return FReply::Handled();
					})
				]
				+ SHorizontalBox::Slot().AutoWidth().Padding(0, 0, 6, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("RebuildAllBtn", "Rebuild All Designs"))
					.OnClicked_Lambda([this]()
					{
						const int32 Count = FUICanvasImporter::RebuildAllImportedDesigns();
						RefreshLists();
						SetStatusMessage(FString::Printf(TEXT("Rebuilt %d design(s) from their source JSON files."), Count));
						return FReply::Handled();
					})
				]
				+ SHorizontalBox::Slot().AutoWidth()
				[
					SNew(SButton)
					.Text(LOCTEXT("RefreshBtn", "Refresh"))
					.OnClicked_Lambda([this]()
					{
						RefreshLists();
						RebuildContent();
						return FReply::Handled();
					})
				]
			]
			+ SVerticalBox::Slot().FillHeight(1.0f)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().AutoWidth().Padding(0, 0, 8, 0)
				[
					SNew(SBox).WidthOverride(330.0f)
					[
						BuildLeftList()
					]
				]
				+ SHorizontalBox::Slot().FillWidth(1.0f)
				[
					BuildRightPane()
				]
			]
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 6, 0, 0)
			[
				SNew(STextBlock)
				.Text(FText::FromString(StatusMessage))
				.ColorAndOpacity(FSlateColor::UseSubduedForeground())
				.AutoWrapText(true)
			]
		]
	];
}

TSharedRef<SWidget> SUICanvasImporterWindow::BuildLeftList()
{
	TSharedRef<SScrollBox> Scroll = SNew(SScrollBox);

	Scroll->AddSlot().Padding(0, 0, 0, 4)
	[
		SNew(STextBlock)
		.Text(LOCTEXT("SamplesHeader", "Bundled Sample Designs"))
		.Font(FAppStyle::GetFontStyle("BoldFont"))
	];

	if (SampleFiles.Num() == 0)
	{
		Scroll->AddSlot().Padding(4, 2, 0, 8)
		[
			SNew(STextBlock)
			.Text(LOCTEXT("NoSamples", "No sample designs found in Resources/Samples/Designs/."))
			.ColorAndOpacity(FSlateColor::UseSubduedForeground())
			.AutoWrapText(true)
		];
	}
	else
	{
		for (const FString& File : SampleFiles)
		{
			const FString FileName = FPaths::GetCleanFilename(File);
			Scroll->AddSlot().Padding(0, 2)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().FillWidth(1.0f).VAlign(VAlign_Center)
				[
					SNew(STextBlock).Text(FText::FromString(FPaths::GetBaseFilename(File)))
				]
				+ SHorizontalBox::Slot().AutoWidth().Padding(4, 0, 0, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("PreviewBtn", "Preview"))
					.OnClicked_Lambda([this, File]()
					{
						PreviewJsonFile(File);
						return FReply::Handled();
					})
				]
				+ SHorizontalBox::Slot().AutoWidth().Padding(4, 0, 0, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("ImportBtn", "Import"))
					.OnClicked_Lambda([this, File, FileName]()
					{
						const FUICanvasImportResult Res = FUICanvasImporter::ImportDesignFile(File, FUICanvasImporter::DefaultContentRoot, true);
						RefreshLists();
						if (Res.bSuccess)
						{
							PreviewDesignAsset(Res.DesignAsset.Get());
							SetStatusMessage(FString::Printf(TEXT("Imported %s -> WBP_%s & DA_%s"),
								*FileName, *Res.DesignAsset->Data.Canvas.ClassName, *Res.DesignAsset->Data.Canvas.ClassName));
						}
						else
						{
							SetStatusMessage(FString::Printf(TEXT("Import failed: %s"), *Res.ErrorMessage));
						}
						return FReply::Handled();
					})
				]
			];
		}
	}

	Scroll->AddSlot().Padding(0, 12, 0, 4)
	[
		SNew(STextBlock)
		.Text(LOCTEXT("ImportedHeader", "Imported Designs in Project"))
		.Font(FAppStyle::GetFontStyle("BoldFont"))
	];

	if (ImportedDesigns.Num() == 0)
	{
		Scroll->AddSlot().Padding(4, 2)
		[
			SNew(STextBlock)
			.Text(LOCTEXT("NoImported", "None yet. Click Import on any sample above."))
			.ColorAndOpacity(FSlateColor::UseSubduedForeground())
			.AutoWrapText(true)
		];
	}
	else
	{
		for (const TWeakObjectPtr<UUICanvasDesign>& WeakDesign : ImportedDesigns)
		{
			UUICanvasDesign* Design = WeakDesign.Get();
			if (!Design)
			{
				continue;
			}
			const FString Label = Design->Data.Canvas.ClassName;
			Scroll->AddSlot().Padding(0, 2)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().FillWidth(1.0f).VAlign(VAlign_Center)
				[
					SNew(STextBlock).Text(FText::FromString(Label))
				]
				+ SHorizontalBox::Slot().AutoWidth().Padding(4, 0, 0, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("PreviewAssetBtn", "Preview"))
					.OnClicked_Lambda([this, WeakDesign]()
					{
						if (UUICanvasDesign* D = WeakDesign.Get())
						{
							PreviewDesignAsset(D);
						}
						return FReply::Handled();
					})
				]
				+ SHorizontalBox::Slot().AutoWidth().Padding(4, 0, 0, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("OpenWbpBtn", "Edit WBP"))
					.OnClicked_Lambda([this, WeakDesign]()
					{
						if (UUICanvasDesign* D = WeakDesign.Get())
						{
							if (UWidgetBlueprint* BP = FUICanvasImporter::FindGeneratedWidgetBlueprint(D->Data.Canvas.ClassName))
							{
								FUICanvasImporter::OpenAssetInEditor(BP);
							}
							else
							{
								FUICanvasImporter::OpenAssetInEditor(D);
							}
						}
						return FReply::Handled();
					})
				]
				+ SHorizontalBox::Slot().AutoWidth().Padding(4, 0, 0, 0)
				[
					SNew(SButton)
					.Text(LOCTEXT("CppBtn", "C++"))
					.ToolTipText(LOCTEXT("CppTip", "Export C++ ViewBase and View stub files for this design."))
					.OnClicked_Lambda([this, WeakDesign]()
					{
						UUICanvasDesign* D = WeakDesign.Get();
						IDesktopPlatform* Desktop = FDesktopPlatformModule::Get();
						if (!D || !Desktop)
						{
							return FReply::Handled();
						}
						const void* ParentWin = FSlateApplication::IsInitialized()
							? FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr)
							: nullptr;
						FString OutDir;
						if (Desktop->OpenDirectoryDialog(ParentWin, TEXT("Export C++ View Stubs"), FPaths::GameSourceDir(), OutDir))
						{
							TArray<FString> Written;
							if (FUICanvasImporter::ExportViewCppStubs(D, OutDir, Written))
							{
								SetStatusMessage(FString::Printf(TEXT("Wrote %d C++ view file(s) to %s"), Written.Num(), *OutDir));
							}
						}
						return FReply::Handled();
					})
				]
			];
		}
	}

	return SNew(SBorder)
		.BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder"))
		.Padding(6.0f)
		[
			Scroll
		];
}

TSharedRef<SWidget> SUICanvasImporterWindow::BuildRightPane()
{
	TSharedRef<SWidget> PreviewContent = PreviewWidget.IsValid()
		? StaticCastSharedRef<SWidget>(
			SNew(SScaleBox)
			.Stretch(EStretch::ScaleToFit)
			[
				SNew(SBox)
				.WidthOverride(static_cast<float>(PreviewWidget->GetReferenceResolution().X))
				.HeightOverride(static_cast<float>(PreviewWidget->GetReferenceResolution().Y))
				[
					PreviewWidget->TakeWidget()
				]
			])
		: StaticCastSharedRef<SWidget>(
			SNew(SBox)
			.HAlign(HAlign_Center)
			.VAlign(VAlign_Center)
			[
				SNew(STextBlock)
				.Text(LOCTEXT("NoPreview", "Click Preview on any design to inspect it live."))
				.ColorAndOpacity(FSlateColor::UseSubduedForeground())
			]);

	return SNew(SVerticalBox)
		+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 6)
		[
			SNew(STextBlock)
			.Text(SelectedSummary.IsEmpty() ? LOCTEXT("PreviewTitle", "Live UMG Preview") : FText::FromString(SelectedSummary))
			.Font(FAppStyle::GetFontStyle("BoldFont"))
		]
		+ SVerticalBox::Slot().FillHeight(1.0f)
		[
			SNew(SBorder)
			.BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder"))
			.Padding(4.0f)
			[
				PreviewContent
			]
		];
}

void UICanvasImporterWindow::Register()
{
	FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabId, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs&)
	{
		return SNew(SDockTab)
			.TabRole(ETabRole::NomadTab)
			[
				SNew(SUICanvasImporterWindow)
			];
	}))
	.SetDisplayName(LOCTEXT("WindowTitle", "UI Canvas Importer & Preview"))
	.SetMenuType(ETabSpawnerMenuType::Hidden);
}

void UICanvasImporterWindow::Unregister()
{
	if (FSlateApplication::IsInitialized())
	{
		FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabId);
	}
}

void UICanvasImporterWindow::Open()
{
	if (FSlateApplication::IsInitialized())
	{
		FGlobalTabmanager::Get()->TryInvokeTab(TabId);
	}
}

bool UICanvasImporterWindow::IsOpen()
{
	if (!FSlateApplication::IsInitialized())
	{
		return false;
	}
	return FGlobalTabmanager::Get()->FindExistingLiveTab(TabId).IsValid();
}

#undef LOCTEXT_NAMESPACE
