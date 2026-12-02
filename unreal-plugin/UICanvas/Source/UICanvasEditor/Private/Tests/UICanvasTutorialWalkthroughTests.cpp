// Copyright Deritu. MIT License.
// Walks every track of the UI Canvas tutorial the way a user would: from a new blank map it presses
// "Do it for me" on each step in order and checks that the step's own detection (IsDone) then sees it as
// done. Same test as the Unity tools' TutorialWalkthroughTests.

#include "Misc/AutomationTest.h"

#if WITH_DEV_AUTOMATION_TESTS

#include "UICanvasTutorialSteps.h"
#include "Tutorial/UICanvasTutorial.h"
#include "AssetRegistry/AssetRegistryModule.h"
#include "AssetRegistry/IAssetRegistry.h"
#include "DirectoryWatcherModule.h"
#include "IDirectoryWatcher.h"
#include "Editor.h"
#include "Editor/EditorEngine.h"
#include "Engine/World.h"
#include "FileHelpers.h"
#include "HAL/FileManager.h"
#include "Misc/App.h"
#include "Misc/PackageName.h"
#include "Misc/Paths.h"
#include "Modules/ModuleManager.h"
#include "ObjectTools.h"
#include "UObject/Package.h"

namespace UICanvasTutorialWalkthrough
{
	/**
	 * Steps whose "Do it for me" would start Play In Editor, package or build, record, open a modal dialog or a
	 * file browser, or rewrite shipped plugin content. Matched by title prefix; they are walked by hand.
	 */
	TArray<FString> ManualSteps()
	{
		// None: every "Do it for me" of this tutorial only edits the level, assets or editor tabs.
		return {};
	}

	bool IsManual(const FString& Title)
	{
		for (const FString& Prefix : ManualSteps())
		{
			if (Title.StartsWith(Prefix, ESearchCase::CaseSensitive))
			{
				return true;
			}
		}
		return false;
	}

	const TCHAR* LevelName(int32 Level)
	{
		switch (Level)
		{
		case 0: return TEXT("Beginner");
		case 1: return TEXT("Intermediate");
		default: return TEXT("Pro");
		}
	}

	IAssetRegistry& AssetRegistry()
	{
		return FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
	}

	/** Packages under /Game, on disk or only in memory. */
	TSet<FName> GamePackages()
	{
		TArray<FAssetData> Assets;
		AssetRegistry().GetAssetsByPath(FName(TEXT("/Game")), Assets, /*bRecursive*/ true);
		TSet<FName> Packages;
		for (const FAssetData& Asset : Assets)
		{
			Packages.Add(Asset.PackageName);
		}
		return Packages;
	}

	/** Folders under the project's Content folder on disk. */
	TSet<FString> ContentFolders()
	{
		TSet<FString> Folders;
		const FString Content = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
		IFileManager::Get().IterateDirectoryRecursively(*Content, [&Folders](const TCHAR* Path, bool bIsDirectory)
		{
			if (bIsDirectory)
			{
				Folders.Add(FString(Path));
			}
			return true;
		});
		return Folders;
	}

	/** Deletes the assets and the empty folders the walkthrough created; everything that was there before stays. */
	void DeleteNewContent(const TSet<FName>& PackagesBefore, const TSet<FString>& FoldersBefore)
	{
		// Let the asset registry see the files the steps saved before they are deleted; otherwise it reports
		// them as "marked as deleted in editor, but modified on disk" on the next frame.
		if (FDirectoryWatcherModule* WatcherModule = FModuleManager::LoadModulePtr<FDirectoryWatcherModule>(TEXT("DirectoryWatcher")))
		{
			if (IDirectoryWatcher* Watcher = WatcherModule->Get())
			{
				Watcher->Tick(0.f);
			}
		}
		AssetRegistry().Tick(-1.f);

		TArray<FAssetData> Assets;
		AssetRegistry().GetAssetsByPath(FName(TEXT("/Game")), Assets, /*bRecursive*/ true);
		TArray<UObject*> Objects;
		for (const FAssetData& Asset : Assets)
		{
			if (!PackagesBefore.Contains(Asset.PackageName))
			{
				if (UObject* Object = Asset.GetAsset())
				{
					Objects.AddUnique(Object);
				}
			}
		}
		if (Objects.Num() > 0)
		{
			ObjectTools::ForceDeleteObjects(Objects, /*ShowConfirmation*/ false);
		}

		TArray<FString> NewFolders;
		for (const FString& Folder : ContentFolders())
		{
			if (!FoldersBefore.Contains(Folder))
			{
				NewFolders.Add(Folder);
			}
		}
		// Deepest first so a parent is already empty when its turn comes; folders that still hold files stay.
		NewFolders.Sort([](const FString& A, const FString& B) { return A.Len() > B.Len(); });
		for (const FString& Folder : NewFolders)
		{
			if (IFileManager::Get().DeleteDirectory(*Folder, /*RequireExists*/ false, /*Tree*/ false))
			{
				FString PackagePath;
				if (FPackageName::TryConvertFilenameToLongPackageName(Folder, PackagePath))
				{
					AssetRegistry().RemovePath(PackagePath);
				}
			}
		}
	}
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasTutorialWalkthroughTest, "Deritu.UICanvas.Tutorial.DoItForMeWalkthrough",
	EAutomationTestFlags::EditorContext | EAutomationTestFlags::EngineFilter)

bool FUICanvasTutorialWalkthroughTest::RunTest(const FString& Parameters)
{
	using namespace UICanvasTutorialWalkthrough;

	if (!GEditor || GEditor->IsPlaySessionInProgress())
	{
		AddError(TEXT("This test needs the editor, without Play In Editor running."));
		return false;
	}
	// The test replaces the open level with new blank maps without saving it: never throw away someone's work.
	const UWorld* OpenWorld = GEditor->GetEditorWorldContext().World();
	if (!FApp::IsUnattended() && OpenWorld && OpenWorld->GetOutermost()->IsDirty())
	{
		AddError(TEXT("The open level has unsaved changes: save or discard them first (this test replaces it with new blank maps)."));
		return false;
	}

	const TSet<FName> PackagesBefore = GamePackages();
	const TSet<FString> FoldersBefore = ContentFolders();
	TArray<FString> ByHand;

	for (int32 LevelIndex = 0; LevelIndex < 3; ++LevelIndex)
	{
		// Every track starts from a new blank map, without asking to save the previous one.
		if (!UEditorLoadingAndSavingUtils::NewBlankMap(/*bSaveExistingMap*/ false))
		{
			AddError(FString::Printf(TEXT("%s: could not open a new blank map."), LevelName(LevelIndex)));
			break;
		}
		GEditor->SelectNone(/*bNoteSelectionChange*/ false, /*bDeselectBSPSurfs*/ true);
		UICanvasTutorial::ConsumeStepProblem();

		// The same function the tutorial window registers, so the test walks exactly what the user sees.
		const TArray<FUICanvasTutorialStep> Steps = UICanvasTutorialSteps::Build(static_cast<EUICanvasTutorialLevel>(LevelIndex));
		for (int32 Index = 0; Index < Steps.Num(); ++Index)
		{
			const FUICanvasTutorialStep& Step = Steps[Index];
			const FString Title = Step.Title.ToString();
			const FString Name = FString::Printf(TEXT("%s #%d \"%s\""), LevelName(LevelIndex), Index + 1, *Title);
			if (IsManual(Title))
			{
				ByHand.Add(Name);
				continue;
			}
			if (Step.DoItForMe)
			{
				Step.DoItForMe();
				const FText Problem = UICanvasTutorial::ConsumeStepProblem();
				if (!Problem.IsEmpty())
				{
					// The step says what it needs from earlier steps (the tutorial panel shows the same message).
					ByHand.Add(FString::Printf(TEXT("%s (needs earlier setup: %s)"), *Name, *Problem.ToString()));
					continue;
				}
				if (GEditor->IsPlaySessionInProgress())
				{
					if (GEditor->IsPlaySessionRequestQueued())
					{
						GEditor->CancelRequestPlaySession();
					}
					if (GEditor->IsPlayingSessionInEditor())
					{
						GEditor->RequestEndPlayMap();
					}
					AddError(FString::Printf(TEXT("%s: starts Play In Editor; add it to ManualSteps."), *Name));
					continue;
				}
			}
			if (!Step.IsDone || Step.IsDone())
			{
				continue;
			}
			if (Step.DoItForMe)
			{
				AddError(FString::Printf(TEXT("%s: not detected as done after \"Do it for me\"."), *Name));
			}
			else
			{
				ByHand.Add(FString::Printf(TEXT("%s (no \"Do it for me\")"), *Name));
			}
		}
	}

	for (const FString& Entry : ByHand)
	{
		AddInfo(FString::Printf(TEXT("Walk by hand: %s"), *Entry));
	}

	// Clean up: drop the level (and every actor the steps spawned), then the assets and folders they created.
	UEditorLoadingAndSavingUtils::NewBlankMap(/*bSaveExistingMap*/ false);
	GEditor->SelectNone(false, true);
	DeleteNewContent(PackagesBefore, FoldersBefore);
	return true;
}

#endif // WITH_DEV_AUTOMATION_TESTS
