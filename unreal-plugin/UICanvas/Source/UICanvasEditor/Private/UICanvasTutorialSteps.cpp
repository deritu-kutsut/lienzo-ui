#include "UICanvasTutorialSteps.h"

#include "AssetRegistry/AssetData.h"
#include "AssetRegistry/AssetRegistryModule.h"
#include "UICanvasDesign.h"
#include "UICanvasImporter.h"
#include "UICanvasImporterWindow.h"
#include "WidgetBlueprint.h"

#define LOCTEXT_NAMESPACE "UICanvasTutorialSteps"

namespace UICanvasTutorialInternal
{
	/** Cheap read-only AssetRegistry check (no asset loading or mutation) for whether DA_<ClassName> exists. */
	bool HasImportedDesignAsset(const FString& ClassName)
	{
		if (!FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
		{
			return false;
		}
		const IAssetRegistry& Registry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
		const FString ObjectPath = FString::Printf(TEXT("%s/Designs/DA_%s.DA_%s"),
			*FUICanvasImporter::DefaultContentRoot, *ClassName, *ClassName);
		return Registry.GetAssetByObjectPath(FSoftObjectPath(ObjectPath)).IsValid();
	}

	/** Cheap read-only AssetRegistry check for whether any UUICanvasDesign asset exists. */
	bool HasAnyImportedDesignAsset()
	{
		if (!FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
		{
			return false;
		}
		const IAssetRegistry& Registry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
		TArray<FAssetData> Assets;
		Registry.GetAssetsByClass(UUICanvasDesign::StaticClass()->GetClassPathName(), Assets, true);
		return Assets.Num() > 0;
	}

	/** Cheap read-only AssetRegistry check for whether WBP_<ClassName> exists. */
	bool HasWidgetBlueprintAsset(const FString& ClassName)
	{
		if (!FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
		{
			return false;
		}
		const IAssetRegistry& Registry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
		const FString ObjectPath = FString::Printf(TEXT("%s/Widgets/WBP_%s.WBP_%s"),
			*FUICanvasImporter::DefaultContentRoot, *ClassName, *ClassName);
		return Registry.GetAssetByObjectPath(FSoftObjectPath(ObjectPath)).IsValid();
	}

	int32 CountImportedDesignAssets()
	{
		if (!FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
		{
			return 0;
		}
		const IAssetRegistry& Registry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
		TArray<FAssetData> Assets;
		Registry.GetAssetsByClass(UUICanvasDesign::StaticClass()->GetClassPathName(), Assets, true);
		return Assets.Num();
	}

	TArray<FUICanvasTutorialStep> BuildBeginner()
	{
		TArray<FUICanvasTutorialStep> Steps;

		// 1. Open Importer & Preview window
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B1Title", "Open the Importer & Preview window");
			S.Body = LOCTEXT("B1Body",
				"UI Canvas imports JSON screen designs (editor-gui/ugui/2 format) and generates native Unreal Engine UMG Widget Blueprints (WBP_*) plus data assets (DA_*).\n\n"
				"In the top menu bar, click Tools > UI Canvas > Importer & Preview to open the importer tab. It lists all seven bundled game UI screens ready to preview or import.");
			S.Tip = LOCTEXT("B1Tip", "You can dock the Importer & Preview tab next to your Viewport or Content Browser.");
			S.IsDone = []() { return UICanvasImporterWindow::IsOpen(); };
			S.DoItForMe = []() { UICanvasImporterWindow::Open(); };
			S.DoItForMeLabel = LOCTEXT("B1Do", "Open Importer window");
			Steps.Add(MoveTemp(S));
		}

		// 2. Import the Main Menu sample
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B2Title", "Import the Main Menu sample");
			S.Body = LOCTEXT("B2Body",
				"In the Importer & Preview window, find MenuPrincipal under Bundled Sample Designs and click Import — or use Tools > UI Canvas > Import design... and pick MenuPrincipal.json.\n\n"
				"UI Canvas creates:\n"
				"- /Game/UICanvas/Designs/DA_MenuPrincipal (the parsed design data asset)\n"
				"- /Game/UICanvas/Widgets/WBP_MenuPrincipal (an editable UMG Widget Blueprint)\n"
				"- /Game/UICanvas/Sprites/Generated/T_Grad_* (the diagonal background gradient texture)");
			S.Tip = LOCTEXT("B2Tip", "Every import is wrapped in an editor transaction and automatically saved to Content/UICanvas/.");
			S.IsDone = []() { return HasImportedDesignAsset(TEXT("MenuPrincipal")) && HasWidgetBlueprintAsset(TEXT("MenuPrincipal")); };
			S.DoItForMe = []()
			{
				const FUICanvasImportResult Res = FUICanvasImporter::ImportBundledSample(TEXT("MenuPrincipal.json"));
				if (Res.WidgetBlueprint)
				{
					FUICanvasImporter::SyncContentBrowserToAsset(Res.WidgetBlueprint);
				}
			};
			S.DoItForMeLabel = LOCTEXT("B2Do", "Import MenuPrincipal.json");
			S.ShowMe = []()
			{
				if (UWidgetBlueprint* BP = FUICanvasImporter::FindGeneratedWidgetBlueprint(TEXT("MenuPrincipal")))
				{
					FUICanvasImporter::SyncContentBrowserToAsset(BP);
				}
				else
				{
					UICanvasImporterWindow::Open();
				}
			};
			Steps.Add(MoveTemp(S));
		}

		// 3. Open the generated Widget Blueprint
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B3Title", "Inspect WBP_MenuPrincipal in UMG Designer");
			S.Body = LOCTEXT("B3Body",
				"Double-click /Game/UICanvas/Widgets/WBP_MenuPrincipal in the Content Browser (or click Edit WBP in the Importer window).\n\n"
				"Notice the Hierarchy panel on the left: the canvas background, gradient backdrop, circular moon, header, vertical menu box, rounded buttons, and version label are all standard UMG widgets you can tweak directly.");
			S.Tip = LOCTEXT("B3Tip", "Set the UMG Designer preview screen size to 1920x1080 (Custom or Television 1080p) to match the design's reference resolution.");
			S.ShowMe = []()
			{
				if (UWidgetBlueprint* BP = FUICanvasImporter::FindGeneratedWidgetBlueprint(TEXT("MenuPrincipal")))
				{
					FUICanvasImporter::OpenAssetInEditor(BP);
				}
			};
			S.ShowMeLabel = LOCTEXT("B3Show", "Open WBP_MenuPrincipal");
			Steps.Add(MoveTemp(S));
		}

		// 4. Test interactive buttons in Live Preview
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B4Title", "Test interactive buttons & onClick actions");
			S.Body = LOCTEXT("B4Body",
				"In the Importer & Preview tab, click Preview next to MenuPrincipal.\n\n"
				"Click the Play button ('Jugar') in the preview pane: its embedded onClick script updates the subtitle text, recolors the button green, and logs a message. Click Quit ('Salir') to toggle the moon's visibility.");
			S.Tip = LOCTEXT("B4Tip", "You can disable embedded onClick scripts on any UUICanvasWidget by unchecking 'Execute Embedded On Click Scripts' when you replace them with game logic.");
			S.ShowMe = []() { UICanvasImporterWindow::Open(); };
			Steps.Add(MoveTemp(S));
		}

		// 5. Import Settings screen (interactive controls)
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B5Title", "Import the Settings screen (all controls)");
			S.Body = LOCTEXT("B5Body",
				"Import Ajustes.json to see every interactive control mapped to UMG:\n"
				"- ScrollView -> UScrollBox with inner content height\n"
				"- Slider -> USlider with rounded bar and circular thumb\n"
				"- Toggle -> UCheckBox + label\n"
				"- Dropdown -> UComboBoxString pre-filled with options\n"
				"- InputField -> UEditableTextBox with hint text and focus border");
			S.IsDone = []() { return HasImportedDesignAsset(TEXT("Ajustes")); };
			S.DoItForMe = []()
			{
				const FUICanvasImportResult Res = FUICanvasImporter::ImportBundledSample(TEXT("Ajustes.json"));
				if (Res.WidgetBlueprint)
				{
					FUICanvasImporter::SyncContentBrowserToAsset(Res.WidgetBlueprint);
				}
			};
			S.DoItForMeLabel = LOCTEXT("B5Do", "Import Ajustes.json");
			S.ShowMe = []()
			{
				if (UWidgetBlueprint* BP = FUICanvasImporter::FindGeneratedWidgetBlueprint(TEXT("Ajustes")))
				{
					FUICanvasImporter::OpenAssetInEditor(BP);
				}
			};
			Steps.Add(MoveTemp(S));
		}

		// 6. Import Pixel Art HUD (PNG sprites + nearest filtering)
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B6Title", "Import the Pixel Art HUD (sprites & crisp filter)");
			S.Body = LOCTEXT("B6Body",
				"Import HUDPixelArt.json. Because canvas.pixelArt is true, UI Canvas automatically imports the bundled PNG icons (sword, shield, potion, coin) into /Game/UICanvas/Sprites/ with Nearest-neighbor filtering, no mipmaps, and UI compression so pixels stay razor-sharp.");
			S.IsDone = []() { return HasImportedDesignAsset(TEXT("HUDPixelArt")); };
			S.DoItForMe = []()
			{
				const FUICanvasImportResult Res = FUICanvasImporter::ImportBundledSample(TEXT("HUDPixelArt.json"));
				if (Res.WidgetBlueprint)
				{
					FUICanvasImporter::SyncContentBrowserToAsset(Res.WidgetBlueprint);
				}
			};
			S.DoItForMeLabel = LOCTEXT("B6Do", "Import HUDPixelArt.json");
			S.ShowMe = []()
			{
				if (UWidgetBlueprint* BP = FUICanvasImporter::FindGeneratedWidgetBlueprint(TEXT("HUDPixelArt")))
				{
					FUICanvasImporter::OpenAssetInEditor(BP);
				}
			};
			Steps.Add(MoveTemp(S));
		}

		// 7. Import the remaining game screens (Inventory, Shop, Dialogue, HUD)
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B7Title", "Import all seven ready-to-use screens");
			S.Body = LOCTEXT("B7Body",
				"Click 'Import All Bundled Samples' in the Importer window (or Tools > UI Canvas > Import all bundled samples) to generate the complete library: Main Menu, Game HUD, Pixel Art HUD, Settings, Inventory (4-column Grid), Blacksmith Shop, and Confirmation Dialogue.");
			S.IsDone = []() { return CountImportedDesignAssets() >= 7; };
			S.DoItForMe = []() { FUICanvasImporter::ImportAllBundledSamples(); };
			S.DoItForMeLabel = LOCTEXT("B7Do", "Import all 7 samples");
			Steps.Add(MoveTemp(S));
		}

		// 8. Display a screen at runtime in Blueprint
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("B8Title", "Show a UI Canvas screen in Play In Editor");
			S.Body = LOCTEXT("B8Body",
				"To display any imported screen in your game, open your Level Blueprint or PlayerController:\n\n"
				"Option A (Widget Blueprint): Create Widget -> Class: WBP_MenuPrincipal -> Add to Viewport.\n"
				"Option B (Data Asset): Call 'Show Design On Viewport' (category UI Canvas) and select DA_MenuPrincipal.\n\n"
				"Bind 'On Element Clicked', 'On Slider Value Changed', 'On Toggle Changed', 'On Dropdown Changed', or 'On Input Committed' directly in Blueprint!");
			S.Tip = LOCTEXT("B8Tip", "Both options share the exact same UUICanvasWidget base class and view API.");
			Steps.Add(MoveTemp(S));
		}

		return Steps;
	}

	TArray<FUICanvasTutorialStep> BuildIntermediate()
	{
		TArray<FUICanvasTutorialStep> Steps;

		// 1. Dual output architecture
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("I1Title", "DataAsset vs Widget Blueprint workflows");
			S.Body = LOCTEXT("I1Body",
				"Every import produces two complementary assets:\n\n"
				"1. DA_<ClassName> (UUICanvasDesign): stores the parsed JSON schema, sprites, gradients, and source file path. Ideal for runtime-built screens or hot-swapping designs.\n"
				"2. WBP_<ClassName> (UWidgetBlueprint parented to UUICanvasWidget): contains a full static UMG WidgetTree you can animate with UMG Sequencer, override in Blueprint Graph, or tweak visually.");
			S.Tip = LOCTEXT("I1Tip", "Keep gameplay logic in a child Blueprint or C++ subclass of UUICanvasWidget so re-importing WBP_* never overwrites your code.");
			S.IsDone = []() { return HasAnyImportedDesignAsset(); };
			S.DoItForMe = []() { FUICanvasImporter::ImportBundledSample(TEXT("MenuPrincipal.json")); };
			S.DoItForMeLabel = LOCTEXT("I1Do", "Import a sample design");
			Steps.Add(MoveTemp(S));
		}

		// 2. Coordinate & anchor mapping
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("I2Title", "Unity Y-up to Unreal UMG Y-down anchors");
			S.Body = LOCTEXT("I2Body",
				"Unity RectTransform uses Y=0 at the bottom and Y=1 at the top, whereas UMG CanvasPanelSlot uses Y=0 at the top and Y=1 at the bottom.\n\n"
				"FUICanvasLogic::ConvertRectToAnchorData automatically flips Minimum/Maximum Y anchors, aligns Pivot (1 - Pivot.Y), converts both point-anchored and stretched-axis offsets, and negates RotationZ for Slate.");
			S.Tip = LOCTEXT("I2Tip", "If a screen looks slightly different at non-16:9 ratios, check Unreal's Project Settings > User Interface > DPI Scale Rule to match your design's MatchWidthOrHeight.");
			Steps.Add(MoveTemp(S));
		}

		// 3. Layout containers & Grids
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("I3Title", "Horizontal, Vertical, Grid, and Scroll layouts");
			S.Body = LOCTEXT("I3Body",
				"Design layout modes map directly to native UMG panels:\n"
				"- Mode 0 (None): UCanvasPanel with exact FAnchorData.\n"
				"- Mode 1 (Horizontal): UHorizontalBox inside a padding UBorder.\n"
				"- Mode 2 (Vertical): UVerticalBox inside a padding UBorder.\n"
				"- Mode 3 (Grid): UGridPanel with column count derived from ContainerWidth, Padding, CellSize, and Spacing (see Inventario.json and TiendaDelHerrero.json).\n"
				"- ScrollView: UScrollBox wrapping an inner USizeBox whose MinDesiredHeight honors contentHeight.");
			S.IsDone = []() { return HasImportedDesignAsset(TEXT("Inventario")) || HasImportedDesignAsset(TEXT("TiendaDelHerrero")); };
			S.DoItForMe = []() { FUICanvasImporter::ImportBundledSample(TEXT("Inventario.json")); };
			S.DoItForMeLabel = LOCTEXT("I3Do", "Import Inventario.json");
			Steps.Add(MoveTemp(S));
		}

		// 4. Styling: rounded corners, outlines, shadows, gradients
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("I4Title", "Styling, gradients, outlines, and Pixel Art mode");
			S.Body = LOCTEXT("I4Body",
				"Rounded rectangles, ellipses, and borders are rendered natively with FSlateRoundedBoxBrush (crisp at any resolution, zero 9-slice artifacts). Diagonal gradients generate a cached 64x64 UTexture2D.\n\n"
				"When canvas.pixelArt is enabled, imported sprites and generated textures switch to TF_Nearest filtering, TMGS_NoMipmaps, NeverStream=true, and uncompressed UI settings.");
			S.Tip = LOCTEXT("I4Tip", "Drop shadows wrap non-text elements in an offset UOverlay layer and configure SetShadowOffset/SetShadowColorAndOpacity on UTextBlock.");
			Steps.Add(MoveTemp(S));
		}

		// 5. Iterating & Rebuild All Designs
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("I5Title", "Iterate quickly with Rebuild All Designs");
			S.Body = LOCTEXT("I5Body",
				"Each DA_<ClassName> asset remembers its original SourceFilePath on disk. Whenever you re-export updated JSON files from your UI design editor, run Tools > UI Canvas > Rebuild all designs.\n\n"
				"UI Canvas refreshes every DA_* data asset, sprite/gradient texture, and WBP_* WidgetTree in place.");
			S.DoItForMe = []() { FUICanvasImporter::RebuildAllImportedDesigns(); };
			S.DoItForMeLabel = LOCTEXT("I5Do", "Rebuild all designs now");
			Steps.Add(MoveTemp(S));
		}

		// 6. Wiring Blueprint events & manipulating elements
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("I6Title", "Wire Blueprint events and View methods");
			S.Body = LOCTEXT("I6Body",
				"In any Widget Blueprint generated by UI Canvas (or any Blueprint holding a UUICanvasWidget), bind:\n"
				"- OnElementClicked(ElementName)\n"
				"- OnSliderValueChanged(ElementName, Value)\n"
				"- OnToggleChanged(ElementName, bIsChecked)\n"
				"- OnDropdownChanged(ElementName, SelectedOption, SelectedIndex)\n"
				"- OnInputCommitted(ElementName, Text)\n\n"
				"Use SetElementText, SetElementColor, SetElementVisible, ToggleElementVisible, and FindWidgetByPath to update your UI from gameplay code.");
			Steps.Add(MoveTemp(S));
		}

		return Steps;
	}

	TArray<FUICanvasTutorialStep> BuildPro()
	{
		TArray<FUICanvasTutorialStep> Steps;

		// 1. Module split & pure logic layer
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("P1Title", "Architecture: Pure Logic, Runtime, and Editor");
			S.Body = LOCTEXT("P1Body",
				"UI Canvas separates concerns cleanly across two modules:\n\n"
				"- Source/UICanvas/Public/Logic/UICanvasLogic.h: pure C++ JSON parser, sRGB->Linear hex color parser, Unity->UMG rect converter, CanvasScaler math, onClick script parser, SDF/gradient pixel generators, and C++ View codegen.\n"
				"- Source/UICanvas/: UUICanvasDesign (UPrimaryDataAsset), FUICanvasWidgetBuilder (builds any UWidgetTree), and UUICanvasWidget (UUserWidget view base + control relays).\n"
				"- Source/UICanvasEditor/: FUICanvasImporter (UWidgetBlueprintFactory + UTexture2D asset creation), SUICanvasImporterWindow, interactive tutorial, and automation tests.");
			Steps.Add(MoveTemp(S));
		}

		// 2. Spawning screens from C++
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("P2Title", "Build screens from C++ (Asset or raw JSON)");
			S.Body = LOCTEXT("P2Body",
				"Spawn a data-driven screen directly in C++ without even needing a Widget Blueprint:\n\n"
				"UUICanvasWidget* Screen = UUICanvasBlueprintLibrary::ShowDesignOnViewport(this, DesignAsset, 0);\n"
				"Screen->OnElementClicked.AddDynamic(this, &AMyHUD::HandleUiClick);\n"
				"Screen->SetElementText(TEXT(\"Points\"), TEXT(\"99 999\"));\n\n"
				"Or parse raw JSON on the fly (for modding, server-driven UI, or tests):\n"
				"UUICanvasWidget* Dynamic = UUICanvasBlueprintLibrary::CreateCanvasWidgetFromJson(this, JsonString);");
			Steps.Add(MoveTemp(S));
		}

		// 3. Generating C++ ViewBase / View stubs
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("P3Title", "Generate C++ ViewBase and View subclasses");
			S.Body = LOCTEXT("P3Body",
				"Just like Unity's <Class>ViewBase.cs and <Class>View.cs, UI Canvas can generate strongly-typed C++ subclasses of UUICanvasWidget.\n\n"
				"Click the 'C++' button next to any imported design in the Importer window (or call FUICanvasImporter::ExportViewCppStubs). It writes <Class>ViewBase.h/.cpp (always refreshed) and <Class>View.h/.cpp (created once, never overwritten) with virtual handlers for every button, slider, toggle, dropdown, and input field.");
			S.ShowMe = []() { UICanvasImporterWindow::Open(); };
			Steps.Add(MoveTemp(S));
		}

		// 4. Extending fonts, sprites, and onClick scripts
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("P4Title", "Custom fonts, sprite resolution, and onClick commands");
			S.Body = LOCTEXT("P4Body",
				"Populate UUICanvasDesign::Fonts (keyed by design font family name) to map custom UFont assets without changing JSON files.\n\n"
				"FUICanvasLogic::ParseOnClickScript supports both Spanish and English verbs (texto/text, color, mensaje/message, ocultar/hide, mostrar/show, alternar/toggle), `yo`/`self`, and `+` string concatenation. Override or listen to OnActionMessage to route custom commands to gameplay systems.");
			Steps.Add(MoveTemp(S));
		}

		// 5. Performance & packaging considerations
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("P5Title", "Performance, clipping, and packaging");
			S.Body = LOCTEXT("P5Body",
				"- Zero per-frame Tick overhead: UUICanvasWidget is completely event-driven via lightweight per-control UObject relays.\n"
				"- Non-interactive elements with raycastTarget=false are set to HitTestInvisible / SelfHitTestInvisible to reduce Slate hit-test grid cost.\n"
				"- Prefer pre-imported WBP_* + DA_* assets in shipping builds so gradients and sprites are cooked UTexture2D assets instead of runtime PNG decodes.\n"
				"- FilterPlugin.ini packages Resources/Samples/ automatically for distribution.");
			Steps.Add(MoveTemp(S));
		}

		// 6. Automation tests
		{
			FUICanvasTutorialStep S;
			S.Title = LOCTEXT("P6Title", "Run the Deritu.UICanvas automation test suite");
			S.Body = LOCTEXT("P6Body",
				"UI Canvas ships with automation tests under Deritu.UICanvas.* covering:\n"
				"- Hex color parsing, Unity->UMG anchor math, CanvasScaler math, onClick parser, SDF/gradient pixel math, identifier sanitization.\n"
				"- Parsing and building runtime UMG widget trees for all 7 bundled designs.\n"
				"- Simulating button clicks, sliders, toggles, dropdowns, inputs, and onClick scripts.\n"
				"- Editor import into UWidgetBlueprint, C++ View codegen, and tutorial track validation.\n\n"
				"Open Session Frontend and filter by 'Deritu.UICanvas'.");
			S.ShowMe = []() { FUICanvasImporter::OpenSessionFrontend(); };
			S.ShowMeLabel = LOCTEXT("P6Show", "Open Session Frontend");
			Steps.Add(MoveTemp(S));
		}

		return Steps;
	}
}

TArray<FUICanvasTutorialStep> UICanvasTutorialSteps::Build(EUICanvasTutorialLevel Level)
{
	switch (Level)
	{
	case EUICanvasTutorialLevel::Beginner: return UICanvasTutorialInternal::BuildBeginner();
	case EUICanvasTutorialLevel::Intermediate: return UICanvasTutorialInternal::BuildIntermediate();
	default: return UICanvasTutorialInternal::BuildPro();
	}
}

#undef LOCTEXT_NAMESPACE
