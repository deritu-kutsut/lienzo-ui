#include "Modules/ModuleManager.h"
#include "Styling/AppStyle.h"
#include "ToolMenus.h"
#include "Tutorial/UICanvasTutorial.h"
#include "UICanvasAutoImporter.h"
#include "UICanvasImporter.h"
#include "UICanvasImporterWindow.h"
#include "UICanvasTutorialSteps.h"

#define LOCTEXT_NAMESPACE "UICanvasEditor"

namespace UICanvasEditorModuleIds
{
	static const FName TutorialTabId(TEXT("UICanvasTutorial"));
	static const FName MenuOwner(TEXT("UICanvasEditorMenus"));
}

class FUICanvasEditorModule : public IModuleInterface
{
public:
	virtual void StartupModule() override
	{
		UICanvasImporterWindow::Register();
		AutoImporter.Start();

		UICanvasTutorial::Register(
			UICanvasEditorModuleIds::TutorialTabId,
			LOCTEXT("ToolName", "UI Canvas"),
			TEXT("UICanvas"),
			FUICanvasBuildTutorialSteps::CreateStatic(&UICanvasTutorialSteps::Build));

		MenuHandle = UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]()
		{
			FToolMenuOwnerScoped OwnerScoped(UICanvasEditorModuleIds::MenuOwner);
			UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
			if (!Menu)
			{
				return;
			}

			// Share the same section as the tutorial entry so all UI Canvas actions sit together under "UI Canvas".
			FToolMenuSection& Section = Menu->FindOrAddSection(UICanvasEditorModuleIds::TutorialTabId, LOCTEXT("ToolName", "UI Canvas"));

			Section.AddMenuEntry(
				TEXT("UICanvas.ImportDesign"),
				LOCTEXT("ImportDesign", "Import design..."),
				LOCTEXT("ImportDesignTooltip", "Choose a UI Canvas .json file and import it into a UMG Widget Blueprint and UUICanvasDesign data asset."),
				FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Import"),
				FUIAction(FExecuteAction::CreateLambda([]() { FUICanvasImporter::ImportDesignWithDialog(); })));

			Section.AddMenuEntry(
				TEXT("UICanvas.ImporterWindow"),
				LOCTEXT("OpenImporterWindow", "Importer & Preview"),
				LOCTEXT("OpenImporterWindowTooltip", "Open the UI Canvas Importer & Live Preview tab to browse bundled samples and imported screens."),
				FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Layout"),
				FUIAction(FExecuteAction::CreateStatic(&UICanvasImporterWindow::Open)));

			Section.AddMenuEntry(
				TEXT("UICanvas.RebuildAll"),
				LOCTEXT("RebuildAll", "Rebuild all designs"),
				LOCTEXT("RebuildAllTooltip", "Re-imports every UUICanvasDesign asset in the project from its source JSON file on disk."),
				FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"),
				FUIAction(FExecuteAction::CreateLambda([]() { FUICanvasImporter::RebuildAllImportedDesigns(); })));

			Section.AddMenuEntry(
				TEXT("UICanvas.ImportAllSamples"),
				LOCTEXT("ImportAllSamples", "Import all bundled samples"),
				LOCTEXT("ImportAllSamplesTooltip", "Imports all seven bundled sample UI designs (Main Menu, HUDs, Settings, Inventory, Shop, Dialogue) into /Game/UICanvas/."),
				FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.PlusCircle"),
				FUIAction(FExecuteAction::CreateLambda([]() { FUICanvasImporter::ImportAllBundledSamples(); })));

			Section.AddMenuEntry(
				TEXT("UICanvas.ImportLienzoDesigns"),
				LOCTEXT("ImportLienzoDesigns", "Re-import Lienzo UI designs"),
				LOCTEXT("ImportLienzoDesignsTooltip", "Imports every design that Lienzo UI exported to <Project>/LienzoUI/Designs into /Game/UICanvas, even the ones that are up to date. The automatic import is set in Project Settings > Plugins > UI Canvas."),
				FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"),
				FUIAction(FExecuteAction::CreateLambda([]() { FUICanvasAutoImporter::ImportNow(true); })));

			Section.AddMenuEntry(
				TEXT("UICanvas.Tests"),
				LOCTEXT("OpenTests", "Run automation tests"),
				LOCTEXT("OpenTestsTooltip", "Opens Session Frontend; filter the Automation tab by \"Deritu.UICanvas\"."),
				FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Check"),
				FUIAction(FExecuteAction::CreateStatic(&FUICanvasImporter::OpenSessionFrontend)));
		}));
	}

	virtual void ShutdownModule() override
	{
		AutoImporter.Stop();
		UToolMenus::UnRegisterStartupCallback(MenuHandle);
		if (UToolMenus* Menus = UToolMenus::TryGet())
		{
			Menus->UnregisterOwner(FToolMenuOwner(UICanvasEditorModuleIds::MenuOwner));
		}
		UICanvasTutorial::Unregister(UICanvasEditorModuleIds::TutorialTabId);
		UICanvasImporterWindow::Unregister();
	}

private:
	FDelegateHandle MenuHandle;
	FUICanvasAutoImporter AutoImporter;
};

IMPLEMENT_MODULE(FUICanvasEditorModule, UICanvasEditor)

#undef LOCTEXT_NAMESPACE
