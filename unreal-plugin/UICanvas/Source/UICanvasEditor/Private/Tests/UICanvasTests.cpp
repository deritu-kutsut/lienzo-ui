#include "CoreMinimal.h"
#include "Misc/AutomationTest.h"

#if WITH_DEV_AUTOMATION_TESTS

#include "Blueprint/WidgetTree.h"
#include "Editor.h"
#include "Engine/World.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Tutorial/UICanvasTutorial.h"
#include "UICanvasDesign.h"
#include "UICanvasImporter.h"
#include "UICanvasTutorialSteps.h"
#include "UICanvasWidget.h"
#include "WidgetBlueprint.h"

namespace UICanvasTestsInternal
{
	constexpr EAutomationTestFlags Flags = EAutomationTestFlags::EditorContext | EAutomationTestFlags::EngineFilter;
}

// ---------------------------------------------------------------- pure logic tests

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasHexColorTest, "Deritu.UICanvas.Logic.HexColorParsing", UICanvasTestsInternal::Flags)
bool FUICanvasHexColorTest::RunTest(const FString& Parameters)
{
	FLinearColor C;
	TestTrue(TEXT("Parses #RRGGBBAA"), FUICanvasLogic::ParseHexColor(TEXT("#FF0000FF"), 1.0f, C));
	TestEqual(TEXT("Red channel"), C.R, 1.0f, 1e-3f);
	TestEqual(TEXT("Green channel"), C.G, 0.0f, 1e-3f);
	TestEqual(TEXT("Blue channel"), C.B, 0.0f, 1e-3f);
	TestEqual(TEXT("Alpha channel"), C.A, 1.0f, 1e-3f);

	TestTrue(TEXT("Parses #RRGGBB with alpha multiplier"), FUICanvasLogic::ParseHexColor(TEXT("#00FF00"), 0.5f, C));
	TestEqual(TEXT("Green channel"), C.G, 1.0f, 1e-3f);
	TestEqual(TEXT("Multiplied alpha"), C.A, 0.5f, 1e-3f);

	TestTrue(TEXT("Parses short #RGB"), FUICanvasLogic::ParseHexColor(TEXT("#00F"), 1.0f, C));
	TestEqual(TEXT("Blue channel"), C.B, 1.0f, 1e-3f);

	TestTrue(TEXT("Parses transparent #00000000"), FUICanvasLogic::ParseHexColor(TEXT("#00000000"), 1.0f, C));
	TestEqual(TEXT("Zero alpha"), C.A, 0.0f, 1e-4f);

	TestFalse(TEXT("Rejects invalid hex"), FUICanvasLogic::ParseHexColor(TEXT("#ZZZZZZ"), 1.0f, C));
	TestEqual(TEXT("Fallback to white on invalid"), C.R, 1.0f, 1e-3f);
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasRectMathTest, "Deritu.UICanvas.Logic.RectToAnchorConversion", UICanvasTestsInternal::Flags)
bool FUICanvasRectMathTest::RunTest(const FString& Parameters)
{
	// Case 1: Point-anchored top-left (Unity anchor [0,1], pivot [0,1], pos [40,-40], size [520,110]).
	{
		FUICanvasRectSpec R;
		R.AnchorMin = FVector2D(0.0, 1.0);
		R.AnchorMax = FVector2D(0.0, 1.0);
		R.Pivot = FVector2D(0.0, 1.0);
		R.AnchoredPosition = FVector2D(40.0, -40.0);
		R.SizeDelta = FVector2D(520.0, 110.0);
		const FAnchorData D = FUICanvasLogic::ConvertRectToAnchorData(R);
		TestEqual(TEXT("Top-left anchor Min.X"), D.Anchors.Minimum.X, 0.0, 1e-4);
		TestEqual(TEXT("Top-left anchor Min.Y"), D.Anchors.Minimum.Y, 0.0, 1e-4);
		TestEqual(TEXT("Top-left alignment.Y"), D.Alignment.Y, 0.0, 1e-4);
		TestEqual(TEXT("Top-left Pos X"), D.Offsets.Left, 40.0f, 1e-3f);
		TestEqual(TEXT("Top-left Pos Y (flipped)"), D.Offsets.Top, 40.0f, 1e-3f);
		TestEqual(TEXT("Top-left Size X"), D.Offsets.Right, 520.0f, 1e-3f);
		TestEqual(TEXT("Top-left Size Y"), D.Offsets.Bottom, 110.0f, 1e-3f);
	}

	// Case 2: Stretched both axes (TiendaDelHerrero Rejilla: anchor [0,0]..[1,1], pivot [0.5,0.5], pos [0,20], sizeDelta [-80,-300]).
	{
		FUICanvasRectSpec R;
		R.AnchorMin = FVector2D(0.0, 0.0);
		R.AnchorMax = FVector2D(1.0, 1.0);
		R.Pivot = FVector2D(0.5, 0.5);
		R.AnchoredPosition = FVector2D(0.0, 20.0);
		R.SizeDelta = FVector2D(-80.0, -300.0);
		const FAnchorData D = FUICanvasLogic::ConvertRectToAnchorData(R);
		TestEqual(TEXT("Stretched Left inset"), D.Offsets.Left, 40.0f, 1e-3f);
		TestEqual(TEXT("Stretched Right inset"), D.Offsets.Right, 40.0f, 1e-3f);
		TestEqual(TEXT("Stretched Top inset"), D.Offsets.Top, 130.0f, 1e-3f);
		TestEqual(TEXT("Stretched Bottom inset"), D.Offsets.Bottom, 170.0f, 1e-3f);
	}

	// Case 3: Horizontally stretched, bottom-anchored (HUDDeJuego health bar: anchor [0,0]..[1,0], pivot [0.5,0], pos [0,21], sizeDelta [-60,34]).
	{
		FUICanvasRectSpec R;
		R.AnchorMin = FVector2D(0.0, 0.0);
		R.AnchorMax = FVector2D(1.0, 0.0);
		R.Pivot = FVector2D(0.5, 0.0);
		R.AnchoredPosition = FVector2D(0.0, 21.0);
		R.SizeDelta = FVector2D(-60.0, 34.0);
		const FAnchorData D = FUICanvasLogic::ConvertRectToAnchorData(R);
		TestEqual(TEXT("H-stretch Y anchor bottom"), D.Anchors.Minimum.Y, 1.0, 1e-4);
		TestEqual(TEXT("H-stretch alignment Y bottom"), D.Alignment.Y, 1.0, 1e-4);
		TestEqual(TEXT("H-stretch Left inset"), D.Offsets.Left, 30.0f, 1e-3f);
		TestEqual(TEXT("H-stretch Right inset"), D.Offsets.Right, 30.0f, 1e-3f);
		TestEqual(TEXT("H-stretch Y pos upward"), D.Offsets.Top, -21.0f, 1e-3f);
		TestEqual(TEXT("H-stretch Y height"), D.Offsets.Bottom, 34.0f, 1e-3f);
	}

	TestEqual(TEXT("RotationZ flips sign for Slate"), FUICanvasLogic::ConvertRotationZ(45.0f), -45.0f, 1e-4f);
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasScalerGridTest, "Deritu.UICanvas.Logic.CanvasScalerAndGridMath", UICanvasTestsInternal::Flags)
bool FUICanvasScalerGridTest::RunTest(const FString& Parameters)
{
	TestEqual(TEXT("Native resolution scale is 1"),
		FUICanvasLogic::ComputeCanvasScale(FVector2D(1920.0, 1080.0), FVector2D(1920.0, 1080.0), 0.5f), 1.0f, 1e-4f);
	TestEqual(TEXT("Half resolution scale is 0.5"),
		FUICanvasLogic::ComputeCanvasScale(FVector2D(960.0, 540.0), FVector2D(1920.0, 1080.0), 0.5f), 0.5f, 1e-4f);
	TestEqual(TEXT("Match width ignores height"),
		FUICanvasLogic::ComputeCanvasScale(FVector2D(3840.0, 1080.0), FVector2D(1920.0, 1080.0), 0.0f), 2.0f, 1e-4f);
	TestEqual(TEXT("Match height ignores width"),
		FUICanvasLogic::ComputeCanvasScale(FVector2D(3840.0, 1080.0), FVector2D(1920.0, 1080.0), 1.0f), 1.0f, 1e-4f);

	// Inventario/TiendaDelHerrero grid: width 760, padding 24/24, cell 160, spacing 24 -> 4 columns (24+4*160+3*24+24 = 760).
	FUICanvasLayoutSpec Grid;
	Grid.Mode = EUICanvasLayoutMode::Grid;
	Grid.PaddingLeft = 24.0f;
	Grid.PaddingRight = 24.0f;
	Grid.CellSize = FVector2D(160.0, 160.0);
	Grid.Spacing = FVector2D(24.0, 24.0);
	TestEqual(TEXT("Inventory grid computes 4 columns"), FUICanvasLogic::ComputeGridColumns(760.0f, Grid), 4);

	TestEqual(TEXT("TextAnchor 0 -> Left/Top"), FUICanvasLogic::TextAnchorToHorizontalAlignment(0), HAlign_Left);
	TestEqual(TEXT("TextAnchor 4 -> Center/Center"), FUICanvasLogic::TextAnchorToVerticalAlignment(4), VAlign_Center);
	TestEqual(TEXT("TextAnchor 8 -> Right/Bottom"), FUICanvasLogic::TextAnchorToHorizontalAlignment(8), HAlign_Right);
	TestEqual(TEXT("TextAnchor 8 -> Bottom"), FUICanvasLogic::TextAnchorToVerticalAlignment(8), VAlign_Bottom);
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasOnClickParserTest, "Deritu.UICanvas.Logic.OnClickScriptParser", UICanvasTestsInternal::Flags)
bool FUICanvasOnClickParserTest::RunTest(const FString& Parameters)
{
	const FString SpanishScript = TEXT("texto(\"Subtítulo\", \"¡Cargando nivel 1...!\");\ncolor(yo, \"#46BE78\");\nmensaje(\"Clic en \" + yo);\nalternar(\"Luna\");\nocultar(\"Ventana\");\nmostrar(\"HUD\");");
	const TArray<FUICanvasActionCommand> Cmds = FUICanvasLogic::ParseOnClickScript(SpanishScript, TEXT("Botón Jugar"));
	TestEqual(TEXT("Parsed 6 commands"), Cmds.Num(), 6);
	if (Cmds.Num() == 6)
	{
		TestEqual(TEXT("Cmd 0 SetText"), Cmds[0].Op, EUICanvasActionOp::SetText);
		TestEqual(TEXT("Cmd 0 Target"), Cmds[0].Target, FString(TEXT("Subtítulo")));
		TestEqual(TEXT("Cmd 0 Value"), Cmds[0].Value, FString(TEXT("¡Cargando nivel 1...!")));

		TestEqual(TEXT("Cmd 1 SetColor"), Cmds[1].Op, EUICanvasActionOp::SetColor);
		TestEqual(TEXT("Cmd 1 yo resolves to self"), Cmds[1].Target, FString(TEXT("Botón Jugar")));
		TestEqual(TEXT("Cmd 1 Hex"), Cmds[1].Value, FString(TEXT("#46BE78")));

		TestEqual(TEXT("Cmd 2 Message"), Cmds[2].Op, EUICanvasActionOp::Message);
		TestEqual(TEXT("Cmd 2 Concat"), Cmds[2].Target, FString(TEXT("Clic en Botón Jugar")));

		TestEqual(TEXT("Cmd 3 Toggle"), Cmds[3].Op, EUICanvasActionOp::ToggleVisibility);
		TestEqual(TEXT("Cmd 4 Hide"), Cmds[4].Op, EUICanvasActionOp::Hide);
		TestEqual(TEXT("Cmd 5 Show"), Cmds[5].Op, EUICanvasActionOp::Show);
	}

	const TArray<FUICanvasActionCommand> EnCmds = FUICanvasLogic::ParseOnClickScript(TEXT("text(\"Title\", \"Ready\"); toggle(self);"), TEXT("PlayBtn"));
	TestEqual(TEXT("Parsed 2 English commands"), EnCmds.Num(), 2);
	if (EnCmds.Num() == 2)
	{
		TestEqual(TEXT("English text op"), EnCmds[0].Op, EUICanvasActionOp::SetText);
		TestEqual(TEXT("English toggle self"), EnCmds[1].Target, FString(TEXT("PlayBtn")));
	}
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasProceduralSpritesTest, "Deritu.UICanvas.Logic.ProceduralSpritesMath", UICanvasTestsInternal::Flags)
bool FUICanvasProceduralSpritesTest::RunTest(const FString& Parameters)
{
	int32 Size = 0;
	TArray<FColor> Pixels;

	// Rounded rectangle fill: center is opaque, extreme corner is transparent.
	FUICanvasLogic::GenerateRoundedRectPixels(16.0f, 0.0f, Size, Pixels);
	TestTrue(TEXT("Rounded rect valid size"), Size > 32 && Pixels.Num() == Size * Size);
	TestEqual(TEXT("Center pixel opaque"), Pixels[(Size / 2) * Size + (Size / 2)].A, static_cast<uint8>(255));
	TestEqual(TEXT("Corner pixel transparent"), Pixels[0].A, static_cast<uint8>(0));

	// Rounded rectangle ring: center is transparent when stroke > 0.
	FUICanvasLogic::GenerateRoundedRectPixels(16.0f, 3.0f, Size, Pixels);
	TestEqual(TEXT("Ring center transparent"), Pixels[(Size / 2) * Size + (Size / 2)].A, static_cast<uint8>(0));

	// Ellipse fill vs ring.
	FUICanvasLogic::GenerateEllipsePixels(0, Size, Pixels);
	TestEqual(TEXT("Ellipse size 256"), Size, 256);
	TestEqual(TEXT("Ellipse center opaque"), Pixels[128 * 256 + 128].A, static_cast<uint8>(255));
	TestEqual(TEXT("Ellipse corner transparent"), Pixels[0].A, static_cast<uint8>(0));

	FUICanvasLogic::GenerateEllipsePixels(4, Size, Pixels);
	TestEqual(TEXT("Ellipse ring center transparent"), Pixels[128 * 256 + 128].A, static_cast<uint8>(0));

	// Diagonal gradient: top-left matches A, bottom-right matches B.
	FUICanvasLogic::GenerateGradientPixels(FLinearColor::Red, FLinearColor::Blue, Size, Pixels);
	TestEqual(TEXT("Gradient size 64"), Size, 64);
	TestTrue(TEXT("Top-left is red-dominant"), Pixels[0].R > 240 && Pixels[0].B < 15);
	TestTrue(TEXT("Bottom-right is blue-dominant"), Pixels[Size * Size - 1].B > 240 && Pixels[Size * Size - 1].R < 15);
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasIdentifiersTest, "Deritu.UICanvas.Logic.IdentifierAndPathSanitization", UICanvasTestsInternal::Flags)
bool FUICanvasIdentifiersTest::RunTest(const FString& Parameters)
{
	TestEqual(TEXT("Folds Spanish accents to PascalCase"),
		FUICanvasLogic::SanitizePascalIdentifier(TEXT("Botón Créditos")), FString(TEXT("BotonCreditos")));
	TestEqual(TEXT("Folds camelCase"),
		FUICanvasLogic::SanitizeCamelIdentifier(TEXT("Título ventana")), FString(TEXT("tituloVentana")));
	TestEqual(TEXT("Prefixes leading digits"),
		FUICanvasLogic::SanitizePascalIdentifier(TEXT("123Slot")), FString(TEXT("E123Slot")));

	TSet<FName> Used;
	const FName First = FUICanvasLogic::MakeUniqueWidgetName(TEXT("Slot"), Used);
	const FName Second = FUICanvasLogic::MakeUniqueWidgetName(TEXT("Slot"), Used);
	TestNotEqual(TEXT("Unique names differ"), First, Second);
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasParseBundledSamplesTest, "Deritu.UICanvas.Logic.ParseAllBundledDesigns", UICanvasTestsInternal::Flags)
bool FUICanvasParseBundledSamplesTest::RunTest(const FString& Parameters)
{
	const TArray<FString> Samples = FUICanvasImporter::ListBundledSampleFiles();
	TestEqual(TEXT("All 7 bundled sample JSON files exist"), Samples.Num(), 7);

	for (const FString& File : Samples)
	{
		FString JsonText;
		TestTrue(FString::Printf(TEXT("Read %s"), *FPaths::GetCleanFilename(File)), FFileHelper::LoadFileToString(JsonText, *File));

		FUICanvasDesignData Design;
		FString Error;
		TestTrue(FString::Printf(TEXT("Parse %s"), *FPaths::GetCleanFilename(File)), FUICanvasLogic::ParseDesignJson(JsonText, Design, Error));
		TestTrue(FString::Printf(TEXT("%s has elements"), *FPaths::GetCleanFilename(File)), Design.Elements.Num() > 0);
		TestTrue(FString::Printf(TEXT("%s has valid reference resolution"), *FPaths::GetCleanFilename(File)),
			Design.Canvas.ReferenceResolution.X > 0.0 && Design.Canvas.ReferenceResolution.Y > 0.0);
	}
	return true;
}

// ---------------------------------------------------------------- runtime UMG tests

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasBuildAllWidgetsTest, "Deritu.UICanvas.Runtime.BuildAllBundledWidgets", UICanvasTestsInternal::Flags)
bool FUICanvasBuildAllWidgetsTest::RunTest(const FString& Parameters)
{
	UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
	if (!TestNotNull(TEXT("Editor world available"), World))
	{
		return false;
	}

	const TArray<FString> Samples = FUICanvasImporter::ListBundledSampleFiles();
	TestEqual(TEXT("7 sample files found"), Samples.Num(), 7);

	for (const FString& File : Samples)
	{
		FString JsonText;
		FFileHelper::LoadFileToString(JsonText, *File);
		UUICanvasWidget* Widget = CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
		if (!TestNotNull(TEXT("Created UUICanvasWidget"), Widget))
		{
			continue;
		}
		TestTrue(FString::Printf(TEXT("BuildFromJson succeeded for %s"), *FPaths::GetCleanFilename(File)),
			Widget->BuildFromJson(JsonText, FPaths::GetPath(File)));
		TestNotNull(TEXT("WidgetTree RootWidget populated"), Widget->WidgetTree ? Widget->WidgetTree->RootWidget.Get() : nullptr);
		TestTrue(TEXT("Has bound elements"), Widget->GetElementCount() > 0);
	}
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasInteractiveControlsTest, "Deritu.UICanvas.Runtime.InteractiveControlsAndScripts", UICanvasTestsInternal::Flags)
bool FUICanvasInteractiveControlsTest::RunTest(const FString& Parameters)
{
	UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
	if (!TestNotNull(TEXT("Editor world available"), World))
	{
		return false;
	}

	// 1. MenuPrincipal: button clicks run embedded onClick scripts (text, color, message, toggle visibility).
	{
		FString JsonText;
		const FString MenuPath = FPaths::Combine(FUICanvasImporter::GetBundledSamplesDirectory(), TEXT("MenuPrincipal.json"));
		TestTrue(TEXT("Load MenuPrincipal.json"), FFileHelper::LoadFileToString(JsonText, *MenuPath));
		UUICanvasWidget* Menu = CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
		TestTrue(TEXT("Build MenuPrincipal"), Menu && Menu->BuildFromJson(JsonText));
		if (Menu)
		{
			TestNotNull(TEXT("FindWidgetByPath finds Header/Title"), Menu->FindWidgetByPath(TEXT("Cabecera/Título")));
			TestEqual(TEXT("Initial subtitle"), Menu->GetElementText(TEXT("Subtítulo")), FString(TEXT("Una demo de interfaz")));

			TestTrue(TEXT("Simulate Play button click"), Menu->SimulateButtonClick(TEXT("Botón Jugar")));
			TestEqual(TEXT("Subtitle updated by onClick script"), Menu->GetElementText(TEXT("Subtítulo")), FString(TEXT("¡Cargando nivel 1...!")));
			TestEqual(TEXT("Action message logged"), Menu->GetLastActionMessage(), FString(TEXT("Clic en Botón Jugar")));

			TestTrue(TEXT("Moon starts visible"), Menu->IsElementVisible(TEXT("Luna")));
			TestTrue(TEXT("Simulate Quit button click"), Menu->SimulateButtonClick(TEXT("Botón Salir")));
			TestFalse(TEXT("Moon hidden after toggle"), Menu->IsElementVisible(TEXT("Luna")));
			TestTrue(TEXT("Simulate Quit click again"), Menu->SimulateButtonClick(TEXT("Botón Salir")));
			TestTrue(TEXT("Moon visible again after second toggle"), Menu->IsElementVisible(TEXT("Luna")));
		}
	}

	// 2. Ajustes: Slider, Toggle, Dropdown, InputField, ScrollView.
	{
		FString JsonText;
		const FString SettingsPath = FPaths::Combine(FUICanvasImporter::GetBundledSamplesDirectory(), TEXT("Ajustes.json"));
		TestTrue(TEXT("Load Ajustes.json"), FFileHelper::LoadFileToString(JsonText, *SettingsPath));
		UUICanvasWidget* Settings = CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
		TestTrue(TEXT("Build Ajustes"), Settings && Settings->BuildFromJson(JsonText));
		if (Settings)
		{
			TestEqual(TEXT("Initial music slider value"), Settings->GetSliderValue(TEXT("Slider Volumen música")), 0.3f, 1e-3f);
			TestTrue(TEXT("Set music slider value"), Settings->SetSliderValue(TEXT("Slider Volumen música"), 0.85f));
			TestEqual(TEXT("Updated music slider value"), Settings->GetSliderValue(TEXT("Slider Volumen música")), 0.85f, 1e-3f);

			TestTrue(TEXT("Fullscreen toggle starts checked"), Settings->IsToggleChecked(TEXT("Pantalla completa")));
			TestTrue(TEXT("Uncheck fullscreen toggle"), Settings->SetToggleChecked(TEXT("Pantalla completa"), false));
			TestFalse(TEXT("Fullscreen toggle unchecked"), Settings->IsToggleChecked(TEXT("Pantalla completa")));

			TestEqual(TEXT("Quality dropdown initial index 2"), Settings->GetDropdownIndex(TEXT("Calidad")), 2);
			TestEqual(TEXT("Quality dropdown initial option Alta"), Settings->GetDropdownSelectedOption(TEXT("Calidad")), FString(TEXT("Alta")));
			TestTrue(TEXT("Change quality dropdown to 3"), Settings->SetDropdownIndex(TEXT("Calidad"), 3));
			TestEqual(TEXT("Quality dropdown updated option Ultra"), Settings->GetDropdownSelectedOption(TEXT("Calidad")), FString(TEXT("Ultra")));

			TestTrue(TEXT("Set player name input"), Settings->SetInputText(TEXT("Nombre jugador"), TEXT("Hero")));
			TestEqual(TEXT("Read player name input"), Settings->GetInputText(TEXT("Nombre jugador")), FString(TEXT("Hero")));
		}
	}

	// 3. VentanaDeDialogo: Accept updates message text; Cancel hides window + overlay.
	{
		FString JsonText;
		const FString DialogPath = FPaths::Combine(FUICanvasImporter::GetBundledSamplesDirectory(), TEXT("VentanaDeDialogo.json"));
		TestTrue(TEXT("Load VentanaDeDialogo.json"), FFileHelper::LoadFileToString(JsonText, *DialogPath));
		UUICanvasWidget* Dialog = CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
		TestTrue(TEXT("Build VentanaDeDialogo"), Dialog && Dialog->BuildFromJson(JsonText));
		if (Dialog)
		{
			TestTrue(TEXT("Click accept"), Dialog->SimulateButtonClick(TEXT("Botón aceptar")));
			TestEqual(TEXT("Message updated"), Dialog->GetElementText(TEXT("Mensaje")), FString(TEXT("¡Partida guardada!")));
			TestTrue(TEXT("Click cancel"), Dialog->SimulateButtonClick(TEXT("Botón cancelar")));
			TestFalse(TEXT("Dialog window hidden"), Dialog->IsElementVisible(TEXT("Ventana")));
			TestFalse(TEXT("Dim overlay hidden"), Dialog->IsElementVisible(TEXT("Oscurecer")));
		}
	}

	return true;
}

// ---------------------------------------------------------------- editor & codegen tests

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasViewCodegenTest, "Deritu.UICanvas.Editor.ViewCodeGeneration", UICanvasTestsInternal::Flags)
bool FUICanvasViewCodegenTest::RunTest(const FString& Parameters)
{
	FString JsonText;
	const FString SettingsPath = FPaths::Combine(FUICanvasImporter::GetBundledSamplesDirectory(), TEXT("Ajustes.json"));
	TestTrue(TEXT("Load Ajustes.json"), FFileHelper::LoadFileToString(JsonText, *SettingsPath));
	FUICanvasDesignData Design;
	FString Err;
	TestTrue(TEXT("Parse Ajustes.json"), FUICanvasLogic::ParseDesignJson(JsonText, Design, Err));

	const FString BaseH = FUICanvasLogic::GenerateViewBaseHeaderCode(Design);
	const FString BaseCpp = FUICanvasLogic::GenerateViewBaseSourceCode(Design);
	const FString ViewH = FUICanvasLogic::GenerateViewSubclassHeaderCode(Design);
	const FString ViewCpp = FUICanvasLogic::GenerateViewSubclassSourceCode(Design);

	TestTrue(TEXT("BaseH defines UCLASS Abstract ViewBase"), BaseH.Contains(TEXT("class UAjustesViewBase : public UUICanvasWidget")));
	TestTrue(TEXT("BaseH declares button virtual"), BaseH.Contains(TEXT("OnBotonVolverClicked()")));
	TestTrue(TEXT("BaseH declares slider virtual"), BaseH.Contains(TEXT("OnSliderVolumenMusicaChanged(float Value)")));
	TestTrue(TEXT("BaseH declares toggle virtual"), BaseH.Contains(TEXT("OnPantallaCompletaChanged(bool bIsChecked)")));
	TestTrue(TEXT("BaseH declares dropdown virtual"), BaseH.Contains(TEXT("OnCalidadChanged(const FString& Option, int32 Index)")));
	TestTrue(TEXT("BaseH declares input virtual"), BaseH.Contains(TEXT("OnNombreJugadorCommitted(const FText& Text)")));
	TestTrue(TEXT("BaseCpp binds delegates"), BaseCpp.Contains(TEXT("OnElementClicked.AddUniqueDynamic")));
	TestTrue(TEXT("ViewH inherits ViewBase"), ViewH.Contains(TEXT("class UAjustesView : public UAjustesViewBase")));
	TestTrue(TEXT("ViewCpp implements override"), ViewCpp.Contains(TEXT("void UAjustesView::OnBotonVolverClicked()")));
	return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasEditorImportTest, "Deritu.UICanvas.Editor.ImportWidgetBlueprint", UICanvasTestsInternal::Flags)
bool FUICanvasEditorImportTest::RunTest(const FString& Parameters)
{
	// Import into a temporary in-memory package path with bSavePackages=false so disk Content/ stays clean.
	const FString TempRoot = TEXT("/Temp/UICanvasAutomationTest");
	const FUICanvasImportResult Res = FUICanvasImporter::ImportBundledSample(TEXT("HUDPixelArt.json"), TempRoot, false);
	TestTrue(TEXT("Import HUDPixelArt succeeded"), Res.bSuccess);
	TestNotNull(TEXT("Design asset created"), Res.DesignAsset.Get());
	TestNotNull(TEXT("WidgetBlueprint created"), Res.WidgetBlueprint.Get());
	TestEqual(TEXT("Imported 4 pixel-art sprites"), Res.ImportedSpriteCount, 4);
	TestEqual(TEXT("Generated 1 gradient texture"), Res.GeneratedGradientCount, 1);
	TestEqual(TEXT("17 elements imported"), Res.ElementCount, 17);

	if (Res.WidgetBlueprint && Res.WidgetBlueprint->WidgetTree)
	{
		TestNotNull(TEXT("WidgetBlueprint WidgetTree has RootWidget"), Res.WidgetBlueprint->WidgetTree->RootWidget.Get());
		TestNotNull(TEXT("WidgetBlueprint compiled GeneratedClass"), Res.WidgetBlueprint->GeneratedClass.Get());
		if (Res.WidgetBlueprint->GeneratedClass)
		{
			const UUICanvasWidget* CDO = Cast<UUICanvasWidget>(Res.WidgetBlueprint->GeneratedClass->GetDefaultObject());
			TestNotNull(TEXT("CDO is UUICanvasWidget"), CDO);
			if (CDO)
			{
				TestEqual(TEXT("CDO stores 17 element bindings"), CDO->ElementBindings.Num(), 17);
				TestEqual(TEXT("CDO references DesignAsset"), CDO->Design.Get(), Res.DesignAsset.Get());
			}
		}
	}
	return true;
}

// ---------------------------------------------------------------- tutorial test

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FUICanvasTutorialTracksTest, "Deritu.UICanvas.Tutorial.TracksValid", UICanvasTestsInternal::Flags)
bool FUICanvasTutorialTracksTest::RunTest(const FString& Parameters)
{
	const EUICanvasTutorialLevel Levels[] = {
		EUICanvasTutorialLevel::Beginner,
		EUICanvasTutorialLevel::Intermediate,
		EUICanvasTutorialLevel::Pro
	};

	for (EUICanvasTutorialLevel Level : Levels)
	{
		const TArray<FUICanvasTutorialStep> Steps = UICanvasTutorialSteps::Build(Level);
		TestTrue(FString::Printf(TEXT("Track %d has at least 5 steps"), static_cast<int32>(Level)), Steps.Num() >= 5);
		for (int32 i = 0; i < Steps.Num(); ++i)
		{
			TestFalse(FString::Printf(TEXT("Track %d step %d has non-empty Title"), static_cast<int32>(Level), i), Steps[i].Title.IsEmpty());
			TestFalse(FString::Printf(TEXT("Track %d step %d has non-empty Body"), static_cast<int32>(Level), i), Steps[i].Body.IsEmpty());
			if (Steps[i].IsDone)
			{
				// Verify IsDone executes safely without crashing.
				(void)Steps[i].IsDone();
			}
		}
	}
	return true;
}

#endif // WITH_DEV_AUTOMATION_TESTS
