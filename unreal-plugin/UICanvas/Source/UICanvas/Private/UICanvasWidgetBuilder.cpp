#include "UICanvasWidgetBuilder.h"

#include "Blueprint/WidgetTree.h"
#include "Brushes/SlateRoundedBoxBrush.h"
#include "Components/Border.h"
#include "Components/Button.h"
#include "Components/ButtonSlot.h"
#include "Components/CanvasPanel.h"
#include "Components/CanvasPanelSlot.h"
#include "Components/CheckBox.h"
#include "Components/ComboBoxString.h"
#include "Components/EditableTextBox.h"
#include "Components/GridPanel.h"
#include "Components/GridSlot.h"
#include "Components/HorizontalBox.h"
#include "Components/HorizontalBoxSlot.h"
#include "Components/Image.h"
#include "Components/Overlay.h"
#include "Components/OverlaySlot.h"
#include "Components/ScaleBox.h"
#include "Components/ScrollBox.h"
#include "Components/SizeBox.h"
#include "Components/Slider.h"
#include "Components/TextBlock.h"
#include "Components/VerticalBox.h"
#include "Components/VerticalBoxSlot.h"
#include "Engine/Texture2D.h"
#include "ImageCore.h"
#include "ImageUtils.h"
#include "Interfaces/IPluginManager.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/Paths.h"
#include "Styling/CoreStyle.h"
#include "Styling/SlateBrush.h"
#include "Styling/SlateTypes.h"
#include "UICanvasDesign.h"
#include "UICanvasLog.h"

namespace UICanvasBuilderInternal
{
	FSlateFontInfo MakeFont(const FUICanvasTextSpec& TextSpec, const FUICanvasBuildContext& Context, float SizeScale = 1.0f)
	{
		const FName Typeface = TextSpec.bBold
			? (TextSpec.bItalic ? FName(TEXT("BoldItalic")) : FName(TEXT("Bold")))
			: (TextSpec.bItalic ? FName(TEXT("Italic")) : FName(TEXT("Regular")));
		// Unity font sizes are specified at 96 DPI while Slate font sizes are in 72 DPI points (0.75 factor).
		const float PointSize = FMath::Max(6.0f, TextSpec.FontSize * 0.75f * SizeScale);
		FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle(Typeface, PointSize);

		if (Context.DesignAsset && !TextSpec.Font.IsEmpty())
		{
			if (const TObjectPtr<UObject>* FoundFont = Context.DesignAsset->Fonts.Find(TextSpec.Font))
			{
				if (FoundFont->Get())
				{
					FontInfo.FontObject = FoundFont->Get();
				}
			}
		}
		return FontInfo;
	}

	ETextJustify::Type ToJustification(EUICanvasTextAlignH AlignH)
	{
		switch (AlignH)
		{
		case EUICanvasTextAlignH::Left: return ETextJustify::Left;
		case EUICanvasTextAlignH::Right: return ETextJustify::Right;
		default: return ETextJustify::Center;
		}
	}

	EHorizontalAlignment ToHAlign(EUICanvasTextAlignH AlignH)
	{
		switch (AlignH)
		{
		case EUICanvasTextAlignH::Left: return HAlign_Left;
		case EUICanvasTextAlignH::Right: return HAlign_Right;
		default: return HAlign_Center;
		}
	}

	EVerticalAlignment ToVAlign(EUICanvasTextAlignV AlignV)
	{
		switch (AlignV)
		{
		case EUICanvasTextAlignV::Top: return VAlign_Top;
		case EUICanvasTextAlignV::Bottom: return VAlign_Bottom;
		default: return VAlign_Center;
		}
	}

	FSlateBrush MakeShapeBrush(
		const FUICanvasElementSpec& El,
		const FLinearColor& FillColor,
		const FLinearColor& OutlineColor,
		UTexture2D* TextureOverride)
	{
		if (TextureOverride)
		{
			FSlateBrush Brush;
			Brush.SetResourceObject(TextureOverride);
			Brush.ImageSize = FVector2D(TextureOverride->GetSizeX(), TextureOverride->GetSizeY());
			Brush.DrawAs = ESlateBrushDrawType::Image;
			Brush.TintColor = FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, El.Image.Alpha));
			return Brush;
		}

		const bool bHasOutline = El.Outline.Width > 0.01f;
		if (El.Shape == EUICanvasShape::Ellipse)
		{
			const float HalfMin = FMath::Max(1.0f, static_cast<float>(FMath::Min(El.Size.X, El.Size.Y)) * 0.5f);
			if (bHasOutline)
			{
				return FSlateRoundedBoxBrush(FillColor, HalfMin, OutlineColor, El.Outline.Width);
			}
			return FSlateRoundedBoxBrush(FillColor, HalfMin);
		}

		if (El.Image.Radius > 0.5f || bHasOutline)
		{
			if (bHasOutline)
			{
				return FSlateRoundedBoxBrush(FillColor, El.Image.Radius, OutlineColor, El.Outline.Width);
			}
			return FSlateRoundedBoxBrush(FillColor, El.Image.Radius);
		}

		FSlateBrush SolidBrush;
		SolidBrush.DrawAs = ESlateBrushDrawType::Box;
		SolidBrush.TintColor = FSlateColor(FillColor);
		return SolidBrush;
	}

	UTexture2D* ResolveElementTexture(
		const FUICanvasElementSpec& El,
		bool bPixelArt,
		const FUICanvasBuildContext& Context)
	{
		if (!El.Image.Source.IsEmpty())
		{
			if (Context.DesignAsset)
			{
				if (UTexture2D* PreImported = Context.DesignAsset->ResolveSprite(El.Image.Source))
				{
					return PreImported;
				}
			}
			UTexture2D* Loaded = FUICanvasWidgetBuilder::LoadTransientSpriteFromDisk(El.Image.Source, Context.SourceDirectory, bPixelArt);
			if (Loaded && Context.OutTransientTextures)
			{
				Context.OutTransientTextures->Add(Loaded);
			}
			return Loaded;
		}

		if (El.Image.bUseGradient)
		{
			if (Context.DesignAsset)
			{
				if (UTexture2D* PreGrad = Context.DesignAsset->ResolveGradient(El.Image.ColorHex, El.Image.GradientToHex))
				{
					return PreGrad;
				}
			}
			FLinearColor ColorA, ColorB;
			FUICanvasLogic::ParseHexColor(El.Image.ColorHex, 1.0f, ColorA);
			FUICanvasLogic::ParseHexColor(El.Image.GradientToHex, 1.0f, ColorB);
			int32 Size = 0;
			TArray<FColor> Pixels;
			FUICanvasLogic::GenerateGradientPixels(ColorA, ColorB, Size, Pixels);
			UTexture2D* GradTex = FUICanvasWidgetBuilder::CreateTransientTexture(Size, Size, Pixels, bPixelArt);
			if (GradTex && Context.OutTransientTextures)
			{
				Context.OutTransientTextures->Add(GradTex);
			}
			return GradTex;
		}

		return nullptr;
	}

	void ApplyTextStyle(UTextBlock* TextBlock, const FUICanvasElementSpec& El, const FString& Value, const FUICanvasBuildContext& Context, float SizeScale = 1.0f)
	{
		if (!TextBlock)
		{
			return;
		}
		FLinearColor TextColor;
		FUICanvasLogic::ParseHexColor(El.Text.ColorHex, El.Image.Alpha, TextColor);
		TextBlock->SetText(FText::FromString(Value));
		TextBlock->SetFont(MakeFont(El.Text, Context, SizeScale));
		TextBlock->SetColorAndOpacity(FSlateColor(TextColor));
		TextBlock->SetJustification(ToJustification(El.Text.AlignH));
		TextBlock->SetAutoWrapText(true);
		if (El.Shadow.bEnabled)
		{
			FLinearColor ShadowColor;
			FUICanvasLogic::ParseHexColor(El.Shadow.ColorHex, 1.0f, ShadowColor);
			TextBlock->SetShadowColorAndOpacity(ShadowColor);
			TextBlock->SetShadowOffset(FVector2D(El.Shadow.Offset.X, -El.Shadow.Offset.Y));
		}
	}

	struct FContainerInfo
	{
		UPanelWidget* Panel = nullptr;
		EUICanvasLayoutMode LayoutMode = EUICanvasLayoutMode::None;
		FUICanvasLayoutSpec LayoutSpec;
		int32 GridColumns = 1;
		int32 ChildCount = 0;
	};

	void AttachToContainer(
		UWidgetTree* Tree,
		TSet<FName>& UsedNames,
		FContainerInfo& Container,
		UWidget* ChildWidget,
		const FUICanvasElementSpec& ChildSpec)
	{
		if (!Container.Panel || !ChildWidget)
		{
			return;
		}

		if (Container.LayoutMode == EUICanvasLayoutMode::None)
		{
			if (UCanvasPanel* Canvas = Cast<UCanvasPanel>(Container.Panel))
			{
				if (UCanvasPanelSlot* Slot = Canvas->AddChildToCanvas(ChildWidget))
				{
					Slot->SetLayout(FUICanvasLogic::ConvertRectToAnchorData(ChildSpec.Rect));
				}
			}
			else
			{
				Container.Panel->AddChild(ChildWidget);
			}
			Container.ChildCount++;
			return;
		}

		const FUICanvasLayoutSpec& Lay = Container.LayoutSpec;
		const EHorizontalAlignment HAlign = FUICanvasLogic::TextAnchorToHorizontalAlignment(Lay.ChildAlignment);
		const EVerticalAlignment VAlign = FUICanvasLogic::TextAnchorToVerticalAlignment(Lay.ChildAlignment);

		// Wrap non-expanded children in a USizeBox so their designed pixel size is preserved inside Box/Grid layouts.
		UWidget* SlottedWidget = ChildWidget;
		const bool bNeedsExplicitW = (Container.LayoutMode == EUICanvasLayoutMode::Grid) || !Lay.bExpandWidth;
		const bool bNeedsExplicitH = (Container.LayoutMode == EUICanvasLayoutMode::Grid) || !Lay.bExpandHeight;
		if (bNeedsExplicitW || bNeedsExplicitH)
		{
			USizeBox* Box = Tree->ConstructWidget<USizeBox>(USizeBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(ChildSpec.Name + TEXT("_Size"), UsedNames));
			if (Container.LayoutMode == EUICanvasLayoutMode::Grid)
			{
				Box->SetWidthOverride(static_cast<float>(Lay.CellSize.X));
				Box->SetHeightOverride(static_cast<float>(Lay.CellSize.Y));
			}
			else
			{
				if (bNeedsExplicitW) { Box->SetWidthOverride(static_cast<float>(ChildSpec.Size.X)); }
				if (bNeedsExplicitH) { Box->SetHeightOverride(static_cast<float>(ChildSpec.Size.Y)); }
			}
			Box->SetContent(ChildWidget);
			SlottedWidget = Box;
		}

		const int32 Idx = Container.ChildCount++;

		if (Container.LayoutMode == EUICanvasLayoutMode::Horizontal)
		{
			if (UHorizontalBox* HBox = Cast<UHorizontalBox>(Container.Panel))
			{
				if (UHorizontalBoxSlot* Slot = HBox->AddChildToHorizontalBox(SlottedWidget))
				{
					Slot->SetHorizontalAlignment(Lay.bExpandWidth ? HAlign_Fill : HAlign);
					Slot->SetVerticalAlignment(Lay.bExpandHeight ? VAlign_Fill : VAlign);
					Slot->SetSize(FSlateChildSize(Lay.bExpandWidth ? ESlateSizeRule::Fill : ESlateSizeRule::Automatic));
					if (Idx > 0 && Lay.Spacing.X > 0.0)
					{
						Slot->SetPadding(FMargin(static_cast<float>(Lay.Spacing.X), 0.0f, 0.0f, 0.0f));
					}
				}
			}
		}
		else if (Container.LayoutMode == EUICanvasLayoutMode::Vertical)
		{
			if (UVerticalBox* VBox = Cast<UVerticalBox>(Container.Panel))
			{
				if (UVerticalBoxSlot* Slot = VBox->AddChildToVerticalBox(SlottedWidget))
				{
					Slot->SetHorizontalAlignment(Lay.bExpandWidth ? HAlign_Fill : HAlign);
					Slot->SetVerticalAlignment(Lay.bExpandHeight ? VAlign_Fill : VAlign);
					Slot->SetSize(FSlateChildSize(Lay.bExpandHeight ? ESlateSizeRule::Fill : ESlateSizeRule::Automatic));
					if (Idx > 0 && Lay.Spacing.Y > 0.0)
					{
						Slot->SetPadding(FMargin(0.0f, static_cast<float>(Lay.Spacing.Y), 0.0f, 0.0f));
					}
				}
			}
		}
		else if (Container.LayoutMode == EUICanvasLayoutMode::Grid)
		{
			if (UGridPanel* Grid = Cast<UGridPanel>(Container.Panel))
			{
				const int32 Cols = FMath::Max(1, Container.GridColumns);
				const int32 Row = Idx / Cols;
				const int32 Col = Idx % Cols;
				if (UGridSlot* Slot = Grid->AddChildToGrid(SlottedWidget, Row, Col))
				{
					Slot->SetHorizontalAlignment(HAlign);
					Slot->SetVerticalAlignment(VAlign);
					Slot->SetPadding(FMargin(
						Col > 0 ? static_cast<float>(Lay.Spacing.X) * 0.5f : 0.0f,
						Row > 0 ? static_cast<float>(Lay.Spacing.Y) * 0.5f : 0.0f,
						static_cast<float>(Lay.Spacing.X) * 0.5f,
						static_cast<float>(Lay.Spacing.Y) * 0.5f));
				}
			}
		}
	}

	/** Creates the child container panel (Canvas, HorizontalBox, VerticalBox, or GridPanel) wrapped with padding if needed. */
	UPanelWidget* CreateLayoutContainer(
		UWidgetTree* Tree,
		TSet<FName>& UsedNames,
		const FUICanvasElementSpec& El,
		UWidget*& OutWrapperWidget)
	{
		if (El.Layout.Mode == EUICanvasLayoutMode::None)
		{
			UCanvasPanel* Canvas = Tree->ConstructWidget<UCanvasPanel>(UCanvasPanel::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Children"), UsedNames));
			OutWrapperWidget = Canvas;
			return Canvas;
		}

		UPanelWidget* LayoutPanel = nullptr;
		if (El.Layout.Mode == EUICanvasLayoutMode::Horizontal)
		{
			LayoutPanel = Tree->ConstructWidget<UHorizontalBox>(UHorizontalBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_HBox"), UsedNames));
		}
		else if (El.Layout.Mode == EUICanvasLayoutMode::Vertical)
		{
			LayoutPanel = Tree->ConstructWidget<UVerticalBox>(UVerticalBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_VBox"), UsedNames));
		}
		else
		{
			LayoutPanel = Tree->ConstructWidget<UGridPanel>(UGridPanel::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Grid"), UsedNames));
		}

		UBorder* PadBorder = Tree->ConstructWidget<UBorder>(UBorder::StaticClass(),
			FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Pad"), UsedNames));
		PadBorder->SetBrushColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f));
		PadBorder->SetPadding(FMargin(
			El.Layout.PaddingLeft,
			El.Layout.PaddingTop,
			El.Layout.PaddingRight,
			El.Layout.PaddingBottom));
		const EHorizontalAlignment HAlign = FUICanvasLogic::TextAnchorToHorizontalAlignment(El.Layout.ChildAlignment);
		const EVerticalAlignment VAlign = FUICanvasLogic::TextAnchorToVerticalAlignment(El.Layout.ChildAlignment);
		PadBorder->SetHorizontalAlignment(El.Layout.bExpandWidth ? HAlign_Fill : HAlign);
		PadBorder->SetVerticalAlignment(El.Layout.bExpandHeight ? VAlign_Fill : VAlign);
		PadBorder->SetContent(LayoutPanel);
		OutWrapperWidget = PadBorder;
		return LayoutPanel;
	}

	/** Wraps a widget with a subtle offset shadow layer when El.Shadow.bEnabled is true. */
	UWidget* WrapWithDropShadowIfNeeded(
		UWidgetTree* Tree,
		TSet<FName>& UsedNames,
		const FUICanvasElementSpec& El,
		UWidget* InnerWidget)
	{
		if (!El.Shadow.bEnabled || El.Type == EUICanvasElementType::Text || El.Type == EUICanvasElementType::Empty)
		{
			return InnerWidget;
		}

		UOverlay* ShadowOverlay = Tree->ConstructWidget<UOverlay>(UOverlay::StaticClass(),
			FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_ShadowWrap"), UsedNames));
		FLinearColor ShadowColor;
		FUICanvasLogic::ParseHexColor(El.Shadow.ColorHex, El.Image.Alpha, ShadowColor);

		UImage* ShadowImg = Tree->ConstructWidget<UImage>(UImage::StaticClass(),
			FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Shadow"), UsedNames));
		FUICanvasElementSpec ShadowSpec = El;
		ShadowSpec.Outline.Width = 0.0f;
		ShadowImg->SetBrush(MakeShapeBrush(ShadowSpec, ShadowColor, FLinearColor::Transparent, nullptr));
		ShadowImg->SetVisibility(ESlateVisibility::HitTestInvisible);
		ShadowImg->SetRenderTranslation(FVector2D(El.Shadow.Offset.X, -El.Shadow.Offset.Y));

		if (UOverlaySlot* ShadowSlot = ShadowOverlay->AddChildToOverlay(ShadowImg))
		{
			ShadowSlot->SetHorizontalAlignment(HAlign_Fill);
			ShadowSlot->SetVerticalAlignment(VAlign_Fill);
		}
		if (UOverlaySlot* MainSlot = ShadowOverlay->AddChildToOverlay(InnerWidget))
		{
			MainSlot->SetHorizontalAlignment(HAlign_Fill);
			MainSlot->SetVerticalAlignment(VAlign_Fill);
		}
		return ShadowOverlay;
	}
}

bool FUICanvasWidgetBuilder::PopulateWidgetTree(
	UWidgetTree* TargetTree,
	const FUICanvasDesignData& DesignData,
	const FUICanvasBuildContext& Context,
	TArray<FUICanvasElementBinding>& OutBindings)
{
	OutBindings.Reset();
	if (!TargetTree)
	{
		return false;
	}

	TSet<FName> UsedNames;
	UCanvasPanel* RootCanvas = TargetTree->ConstructWidget<UCanvasPanel>(
		UCanvasPanel::StaticClass(),
		FUICanvasLogic::MakeUniqueWidgetName(DesignData.Canvas.Name.IsEmpty() ? TEXT("CanvasRoot") : DesignData.Canvas.Name, UsedNames));
	if (!RootCanvas)
	{
		return false;
	}
	TargetTree->RootWidget = RootCanvas;

	// Canvas solid background (matches EditorGuiImporter: created when alpha > 0.001).
	FLinearColor CanvasBg;
	if (FUICanvasLogic::ParseHexColor(DesignData.Canvas.BackgroundHex, 1.0f, CanvasBg) && CanvasBg.A > 0.001f)
	{
		UImage* BgImg = TargetTree->ConstructWidget<UImage>(
			UImage::StaticClass(),
			FUICanvasLogic::MakeUniqueWidgetName(TEXT("CanvasBackground"), UsedNames));
		FSlateBrush BgBrush;
		BgBrush.DrawAs = ESlateBrushDrawType::Box;
		BgBrush.TintColor = FSlateColor(CanvasBg);
		BgImg->SetBrush(BgBrush);
		BgImg->SetVisibility(ESlateVisibility::HitTestInvisible);
		if (UCanvasPanelSlot* BgSlot = RootCanvas->AddChildToCanvas(BgImg))
		{
			BgSlot->SetAnchors(FAnchors(0.0f, 0.0f, 1.0f, 1.0f));
			BgSlot->SetAlignment(FVector2D::ZeroVector);
			BgSlot->SetOffsets(FMargin(0.0f));
		}
	}

	// Track which elements have children so leaf widgets stay lean and containers support child layout.
	TSet<int32> ElementsWithChildren;
	for (const FUICanvasElementSpec& El : DesignData.Elements)
	{
		if (DesignData.Elements.IsValidIndex(El.ParentIndex))
		{
			ElementsWithChildren.Add(El.ParentIndex);
		}
	}

	UICanvasBuilderInternal::FContainerInfo RootContainer;
	RootContainer.Panel = RootCanvas;
	RootContainer.LayoutMode = EUICanvasLayoutMode::None;

	TMap<int32, UICanvasBuilderInternal::FContainerInfo> Containers;

	for (int32 i = 0; i < DesignData.Elements.Num(); ++i)
	{
		const FUICanvasElementSpec& El = DesignData.Elements[i];
		const bool bHasChildren = ElementsWithChildren.Contains(i) || El.Layout.Mode != EUICanvasLayoutMode::None || El.Type == EUICanvasElementType::ScrollView;

		FLinearColor FillColor;
		FUICanvasLogic::ParseHexColor(El.Image.ColorHex, El.Image.Alpha, FillColor);
		FLinearColor OutlineColor;
		FUICanvasLogic::ParseHexColor(El.Outline.ColorHex, El.Image.Alpha, OutlineColor);

		UWidget* PrimaryWidget = nullptr;
		UWidget* VisualWidget = nullptr;
		UWidget* ControlWidget = nullptr;
		UTextBlock* TextWidget = nullptr;
		UICanvasBuilderInternal::FContainerInfo ChildContainer;

		switch (El.Type)
		{
		case EUICanvasElementType::Empty:
		{
			UWidget* Wrapper = nullptr;
			UPanelWidget* Panel = UICanvasBuilderInternal::CreateLayoutContainer(TargetTree, UsedNames, El, Wrapper);
			PrimaryWidget = Wrapper;
			ChildContainer.Panel = Panel;
			ChildContainer.LayoutMode = El.Layout.Mode;
			ChildContainer.LayoutSpec = El.Layout;
			ChildContainer.GridColumns = FUICanvasLogic::ComputeGridColumns(static_cast<float>(El.Size.X), El.Layout);
			break;
		}

		case EUICanvasElementType::Text:
		{
			UTextBlock* Txt = TargetTree->ConstructWidget<UTextBlock>(
				UTextBlock::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));
			UICanvasBuilderInternal::ApplyTextStyle(Txt, El, El.Text.Value, Context);
			TextWidget = Txt;
			VisualWidget = Txt;

			// Wrap in a transparent UBorder so horizontal & vertical alignment and padding match Unity TMP.
			UBorder* AlignBox = TargetTree->ConstructWidget<UBorder>(
				UBorder::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Box"), UsedNames));
			AlignBox->SetBrushColor(FLinearColor::Transparent);
			AlignBox->SetPadding(FMargin(El.Text.PaddingLeft, El.Text.PaddingVertical, El.Text.PaddingRight, El.Text.PaddingVertical));
			AlignBox->SetHorizontalAlignment(HAlign_Fill);
			AlignBox->SetVerticalAlignment(UICanvasBuilderInternal::ToVAlign(El.Text.AlignV));
			AlignBox->SetContent(Txt);
			PrimaryWidget = AlignBox;
			break;
		}

		case EUICanvasElementType::Button:
		{
			UTexture2D* Tex = UICanvasBuilderInternal::ResolveElementTexture(El, DesignData.Canvas.bPixelArt, Context);
			UButton* Btn = TargetTree->ConstructWidget<UButton>(
				UButton::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));

			FButtonStyle Style = FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
			const FSlateBrush NormalBrush = UICanvasBuilderInternal::MakeShapeBrush(El, FillColor, OutlineColor, Tex);
			const FLinearColor HoveredColor = FMath::Lerp(FillColor, FLinearColor::White, 0.14f);
			const FLinearColor PressedColor = FMath::Lerp(FillColor, FLinearColor::Black, 0.16f);
			const FLinearColor DisabledColor = FLinearColor(FillColor.R * 0.6f, FillColor.G * 0.6f, FillColor.B * 0.6f, FillColor.A * 0.5f);

			Style.SetNormal(NormalBrush);
			Style.SetHovered(UICanvasBuilderInternal::MakeShapeBrush(El, HoveredColor, OutlineColor, Tex));
			Style.SetPressed(UICanvasBuilderInternal::MakeShapeBrush(El, PressedColor, OutlineColor, Tex));
			Style.SetDisabled(UICanvasBuilderInternal::MakeShapeBrush(El, DisabledColor, OutlineColor, Tex));
			Style.SetNormalPadding(FMargin(El.Text.PaddingLeft, El.Text.PaddingVertical, El.Text.PaddingRight, El.Text.PaddingVertical));
			Style.SetPressedPadding(FMargin(El.Text.PaddingLeft, El.Text.PaddingVertical + 1.0f, El.Text.PaddingRight, El.Text.PaddingVertical));
			Btn->SetStyle(Style);
			Btn->SetIsEnabled(El.bInteractable);

			if (El.Text.bHasText)
			{
				UTextBlock* Label = TargetTree->ConstructWidget<UTextBlock>(
					UTextBlock::StaticClass(),
					FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Label"), UsedNames));
				UICanvasBuilderInternal::ApplyTextStyle(Label, El, El.Text.Value, Context);
				Label->SetVisibility(ESlateVisibility::HitTestInvisible);
				if (UButtonSlot* BtnSlot = Cast<UButtonSlot>(Btn->AddChild(Label)))
				{
					BtnSlot->SetHorizontalAlignment(UICanvasBuilderInternal::ToHAlign(El.Text.AlignH));
					BtnSlot->SetVerticalAlignment(UICanvasBuilderInternal::ToVAlign(El.Text.AlignV));
					BtnSlot->SetPadding(FMargin(0.0f));
				}
				TextWidget = Label;
			}

			ControlWidget = Btn;
			VisualWidget = Btn;
			PrimaryWidget = Btn;
			break;
		}

		case EUICanvasElementType::Toggle:
		{
			const float BoxSize = FMath::Max(16.0f, static_cast<float>(FMath::Min(El.Size.X, El.Size.Y)) * 0.72f);
			const float BoxRadius = BoxSize * 0.2f;

			UHorizontalBox* Row = TargetTree->ConstructWidget<UHorizontalBox>(
				UHorizontalBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Row"), UsedNames));

			UCheckBox* Check = TargetTree->ConstructWidget<UCheckBox>(
				UCheckBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));

			FCheckBoxStyle Style = FCoreStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Checkbox");
			const FLinearColor UncheckedBorder(0.45f, 0.45f, 0.50f, 1.0f);
			FSlateBrush Unchecked = FSlateRoundedBoxBrush(FLinearColor::White, BoxRadius, UncheckedBorder, 2.0f);
			Unchecked.ImageSize = FVector2D(BoxSize, BoxSize);
			FSlateBrush Checked = FSlateRoundedBoxBrush(FillColor, BoxRadius, FillColor, 2.0f);
			Checked.ImageSize = FVector2D(BoxSize, BoxSize);
			FSlateBrush Hovered = FSlateRoundedBoxBrush(FMath::Lerp(FillColor, FLinearColor::White, 0.2f), BoxRadius, FillColor, 2.0f);
			Hovered.ImageSize = FVector2D(BoxSize, BoxSize);

			Style.SetUncheckedImage(Unchecked);
			Style.SetUncheckedHoveredImage(Unchecked);
			Style.SetUncheckedPressedImage(Unchecked);
			Style.SetCheckedImage(Checked);
			Style.SetCheckedHoveredImage(Hovered);
			Style.SetCheckedPressedImage(Checked);
			Check->SetWidgetStyle(Style);
			Check->SetIsChecked(El.Value > 0.5f);
			Check->SetIsEnabled(El.bInteractable);

			if (UHorizontalBoxSlot* CheckSlot = Row->AddChildToHorizontalBox(Check))
			{
				CheckSlot->SetHorizontalAlignment(HAlign_Left);
				CheckSlot->SetVerticalAlignment(VAlign_Center);
				CheckSlot->SetPadding(FMargin(0.0f, 0.0f, 12.0f, 0.0f));
			}

			if (El.Text.bHasText)
			{
				UTextBlock* Label = TargetTree->ConstructWidget<UTextBlock>(
					UTextBlock::StaticClass(),
					FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Label"), UsedNames));
				UICanvasBuilderInternal::ApplyTextStyle(Label, El, El.Text.Value, Context);
				Label->SetVisibility(ESlateVisibility::HitTestInvisible);
				if (UHorizontalBoxSlot* LabelSlot = Row->AddChildToHorizontalBox(Label))
				{
					LabelSlot->SetHorizontalAlignment(HAlign_Fill);
					LabelSlot->SetVerticalAlignment(VAlign_Center);
					LabelSlot->SetSize(FSlateChildSize(ESlateSizeRule::Fill));
				}
				TextWidget = Label;
			}

			ControlWidget = Check;
			VisualWidget = Check;
			PrimaryWidget = Row;
			break;
		}

		case EUICanvasElementType::Slider:
		{
			USlider* Slider = TargetTree->ConstructWidget<USlider>(
				USlider::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));

			FLinearColor TrackColor;
			FUICanvasLogic::ParseHexColor(El.Image.GradientToHex, El.Image.Alpha, TrackColor);
			const float BarThickness = FMath::Max(4.0f, static_cast<float>(El.Size.Y) * 0.32f);
			const float HandleSize = FMath::Max(12.0f, static_cast<float>(El.Size.Y) * 0.72f);

			FSliderStyle Style = FCoreStyle::Get().GetWidgetStyle<FSliderStyle>("Slider");
			FSlateBrush TrackBrush = FSlateRoundedBoxBrush(TrackColor, BarThickness * 0.5f);
			TrackBrush.ImageSize = FVector2D(BarThickness, BarThickness);
			FSlateBrush ThumbBrush = FSlateRoundedBoxBrush(FLinearColor::White, HandleSize * 0.5f, FillColor, 2.0f);
			ThumbBrush.ImageSize = FVector2D(HandleSize, HandleSize);

			Style.SetNormalBarImage(TrackBrush);
			Style.SetHoveredBarImage(TrackBrush);
			Style.SetDisabledBarImage(TrackBrush);
			Style.SetNormalThumbImage(ThumbBrush);
			Style.SetHoveredThumbImage(ThumbBrush);
			Style.SetDisabledThumbImage(ThumbBrush);
			Style.SetBarThickness(BarThickness);

			Slider->SetWidgetStyle(Style);
			Slider->SetSliderBarColor(FillColor);
			Slider->SetSliderHandleColor(FLinearColor::White);
			Slider->SetMinValue(0.0f);
			Slider->SetMaxValue(1.0f);
			Slider->SetValue(FMath::Clamp(El.Value, 0.0f, 1.0f));
			Slider->SetLocked(!El.bInteractable);
			Slider->SetIsEnabled(El.bInteractable);

			ControlWidget = Slider;
			VisualWidget = Slider;
			PrimaryWidget = Slider;
			break;
		}

		case EUICanvasElementType::InputField:
		{
			UEditableTextBox* InputBox = TargetTree->ConstructWidget<UEditableTextBox>(
				UEditableTextBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));

			FEditableTextBoxStyle Style = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
			const FSlateBrush BgBrush = UICanvasBuilderInternal::MakeShapeBrush(El, FillColor, OutlineColor, nullptr);
			Style.SetBackgroundImageNormal(BgBrush);
			Style.SetBackgroundImageHovered(BgBrush);
			FUICanvasElementSpec FocusedSpec = El;
			FocusedSpec.Outline.Width = FMath::Max(El.Outline.Width, 2.0f);
			Style.SetBackgroundImageFocused(UICanvasBuilderInternal::MakeShapeBrush(FocusedSpec, FillColor, FLinearColor(0.35f, 0.55f, 1.0f, 1.0f), nullptr));
			Style.SetBackgroundImageReadOnly(BgBrush);
			Style.SetPadding(FMargin(El.Text.PaddingLeft, El.Text.PaddingVertical, El.Text.PaddingRight, El.Text.PaddingVertical));
			Style.SetFont(UICanvasBuilderInternal::MakeFont(El.Text, Context));
			Style.SetForegroundColor(FSlateColor(FLinearColor(0.05f, 0.05f, 0.08f, 1.0f)));
			Style.SetFocusedForegroundColor(FSlateColor(FLinearColor(0.05f, 0.05f, 0.08f, 1.0f)));
			InputBox->SetWidgetStyle(Style);
			InputBox->SetHintText(FText::FromString(El.Text.Value));
			InputBox->SetText(FText::GetEmpty());
			InputBox->SetJustification(UICanvasBuilderInternal::ToJustification(El.Text.AlignH));
			InputBox->SetIsEnabled(El.bInteractable);

			ControlWidget = InputBox;
			VisualWidget = InputBox;
			PrimaryWidget = InputBox;
			break;
		}

		case EUICanvasElementType::Dropdown:
		{
			UComboBoxString* Combo = TargetTree->ConstructWidget<UComboBoxString>(
				UComboBoxString::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));

			FComboBoxStyle Style = FCoreStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox");
			const FSlateBrush BgBrush = UICanvasBuilderInternal::MakeShapeBrush(El, FillColor, OutlineColor, nullptr);
			Style.ComboButtonStyle.ButtonStyle.SetNormal(BgBrush);
			Style.ComboButtonStyle.ButtonStyle.SetHovered(UICanvasBuilderInternal::MakeShapeBrush(El, FMath::Lerp(FillColor, FLinearColor::White, 0.1f), OutlineColor, nullptr));
			Style.ComboButtonStyle.ButtonStyle.SetPressed(UICanvasBuilderInternal::MakeShapeBrush(El, FMath::Lerp(FillColor, FLinearColor::Black, 0.1f), OutlineColor, nullptr));
			Combo->SetWidgetStyle(Style);
			Combo->SetContentPadding(FMargin(El.Text.PaddingLeft, El.Text.PaddingVertical, El.Text.PaddingRight * 0.4f, El.Text.PaddingVertical));
			Combo->SetIsEnabled(El.bInteractable);

			Combo->ClearOptions();
			for (const FString& Opt : El.Options)
			{
				Combo->AddOption(Opt);
			}
			if (El.Options.Num() > 0)
			{
				const int32 SelectedIdx = FMath::Clamp(FMath::RoundToInt(El.Value), 0, El.Options.Num() - 1);
				Combo->SetSelectedIndex(SelectedIdx);
			}

			ControlWidget = Combo;
			VisualWidget = Combo;
			PrimaryWidget = Combo;
			break;
		}

		case EUICanvasElementType::ScrollView:
		{
			UTexture2D* Tex = UICanvasBuilderInternal::ResolveElementTexture(El, DesignData.Canvas.bPixelArt, Context);
			UBorder* Frame = TargetTree->ConstructWidget<UBorder>(
				UBorder::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Frame"), UsedNames));
			Frame->SetBrush(UICanvasBuilderInternal::MakeShapeBrush(El, FillColor, OutlineColor, Tex));
			Frame->SetPadding(FMargin(0.0f));
			Frame->SetClipping(EWidgetClipping::ClipToBounds);

			UScrollBox* ScrollBox = TargetTree->ConstructWidget<UScrollBox>(
				UScrollBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));
			ScrollBox->SetOrientation(Orient_Vertical);
			ScrollBox->SetScrollBarVisibility(ESlateVisibility::Visible);
			ScrollBox->SetScrollbarThickness(FVector2D(10.0, 10.0));
			Frame->SetContent(ScrollBox);

			// Inner content box sized to max(contentHeight, size.Y) so Unity anchored children inside ScrollView place cleanly.
			USizeBox* ContentSizeBox = TargetTree->ConstructWidget<USizeBox>(
				USizeBox::StaticClass(),
				FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_ContentSize"), UsedNames));
			const float ContentH = FMath::Max(El.ContentHeight, static_cast<float>(El.Size.Y));
			ContentSizeBox->SetMinDesiredHeight(ContentH);

			UWidget* LayoutWrapper = nullptr;
			UPanelWidget* ContentPanel = UICanvasBuilderInternal::CreateLayoutContainer(TargetTree, UsedNames, El, LayoutWrapper);
			ContentSizeBox->SetContent(LayoutWrapper);
			ScrollBox->AddChild(ContentSizeBox);

			ChildContainer.Panel = ContentPanel;
			ChildContainer.LayoutMode = El.Layout.Mode;
			ChildContainer.LayoutSpec = El.Layout;
			ChildContainer.GridColumns = FUICanvasLogic::ComputeGridColumns(static_cast<float>(El.Size.X), El.Layout);

			ControlWidget = ScrollBox;
			VisualWidget = Frame;
			PrimaryWidget = Frame;
			break;
		}

		case EUICanvasElementType::Panel:
		case EUICanvasElementType::Image:
		default:
		{
			UTexture2D* Tex = UICanvasBuilderInternal::ResolveElementTexture(El, DesignData.Canvas.bPixelArt, Context);
			const FSlateBrush ShapeBrush = UICanvasBuilderInternal::MakeShapeBrush(El, FillColor, OutlineColor, Tex);

			if (!bHasChildren && !El.Text.bHasText)
			{
				UImage* Img = TargetTree->ConstructWidget<UImage>(
					UImage::StaticClass(),
					FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));
				Img->SetBrush(ShapeBrush);
				VisualWidget = Img;

				if (Tex && El.Image.bPreserveAspect)
				{
					UScaleBox* AspectBox = TargetTree->ConstructWidget<UScaleBox>(
						UScaleBox::StaticClass(),
						FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Aspect"), UsedNames));
					AspectBox->SetStretch(EStretch::ScaleToFit);
					AspectBox->SetContent(Img);
					PrimaryWidget = AspectBox;
				}
				else
				{
					PrimaryWidget = Img;
				}
			}
			else
			{
				UOverlay* Overlay = TargetTree->ConstructWidget<UOverlay>(
					UOverlay::StaticClass(),
					FUICanvasLogic::MakeUniqueWidgetName(El.Name, UsedNames));

				UImage* BgImg = TargetTree->ConstructWidget<UImage>(
					UImage::StaticClass(),
					FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Bg"), UsedNames));
				BgImg->SetBrush(ShapeBrush);
				BgImg->SetVisibility(El.bRaycastTarget ? ESlateVisibility::Visible : ESlateVisibility::HitTestInvisible);
				if (UOverlaySlot* BgSlot = Overlay->AddChildToOverlay(BgImg))
				{
					BgSlot->SetHorizontalAlignment(HAlign_Fill);
					BgSlot->SetVerticalAlignment(VAlign_Fill);
				}
				VisualWidget = BgImg;

				if (bHasChildren)
				{
					UWidget* LayoutWrapper = nullptr;
					UPanelWidget* Panel = UICanvasBuilderInternal::CreateLayoutContainer(TargetTree, UsedNames, El, LayoutWrapper);
					if (UOverlaySlot* ChildSlot = Overlay->AddChildToOverlay(LayoutWrapper))
					{
						ChildSlot->SetHorizontalAlignment(HAlign_Fill);
						ChildSlot->SetVerticalAlignment(VAlign_Fill);
					}
					ChildContainer.Panel = Panel;
					ChildContainer.LayoutMode = El.Layout.Mode;
					ChildContainer.LayoutSpec = El.Layout;
					ChildContainer.GridColumns = FUICanvasLogic::ComputeGridColumns(static_cast<float>(El.Size.X), El.Layout);
				}

				if (El.Text.bHasText)
				{
					UTextBlock* Label = TargetTree->ConstructWidget<UTextBlock>(
						UTextBlock::StaticClass(),
						FUICanvasLogic::MakeUniqueWidgetName(El.Name + TEXT("_Text"), UsedNames));
					UICanvasBuilderInternal::ApplyTextStyle(Label, El, El.Text.Value, Context);
					Label->SetVisibility(ESlateVisibility::HitTestInvisible);
					if (UOverlaySlot* TextSlot = Overlay->AddChildToOverlay(Label))
					{
						TextSlot->SetHorizontalAlignment(HAlign_Fill);
						TextSlot->SetVerticalAlignment(UICanvasBuilderInternal::ToVAlign(El.Text.AlignV));
						TextSlot->SetPadding(FMargin(El.Text.PaddingLeft, El.Text.PaddingVertical, El.Text.PaddingRight, El.Text.PaddingVertical));
					}
					TextWidget = Label;
				}

				PrimaryWidget = Overlay;
			}
			break;
		}
		}

		if (!PrimaryWidget)
		{
			continue;
		}

		if (El.bMask && El.Type != EUICanvasElementType::ScrollView)
		{
			PrimaryWidget->SetClipping(EWidgetClipping::ClipToBounds);
		}

		UWidget* RootForElement = UICanvasBuilderInternal::WrapWithDropShadowIfNeeded(TargetTree, UsedNames, El, PrimaryWidget);

		if (!FMath::IsNearlyZero(El.Rect.RotationZ))
		{
			RootForElement->SetRenderTransformPivot(FVector2D(El.Rect.Pivot.X, 1.0 - El.Rect.Pivot.Y));
			RootForElement->SetRenderTransformAngle(FUICanvasLogic::ConvertRotationZ(El.Rect.RotationZ));
		}

		if (!El.bActive)
		{
			RootForElement->SetVisibility(ESlateVisibility::Collapsed);
		}
		else if (!El.bRaycastTarget && El.Type != EUICanvasElementType::Button && El.Type != EUICanvasElementType::Toggle
			&& El.Type != EUICanvasElementType::Slider && El.Type != EUICanvasElementType::InputField
			&& El.Type != EUICanvasElementType::Dropdown && El.Type != EUICanvasElementType::ScrollView)
		{
			RootForElement->SetVisibility(bHasChildren ? ESlateVisibility::SelfHitTestInvisible : ESlateVisibility::HitTestInvisible);
		}

		// Attach to parent container (or RootCanvas).
		UICanvasBuilderInternal::FContainerInfo* ParentContainer = &RootContainer;
		if (El.ParentIndex >= 0)
		{
			if (UICanvasBuilderInternal::FContainerInfo* Found = Containers.Find(El.ParentIndex))
			{
				if (Found->Panel)
				{
					ParentContainer = Found;
				}
			}
		}
		UICanvasBuilderInternal::AttachToContainer(TargetTree, UsedNames, *ParentContainer, RootForElement, El);

		if (ChildContainer.Panel)
		{
			Containers.Add(i, ChildContainer);
		}

		FUICanvasElementBinding Binding;
		Binding.ElementIndex = i;
		Binding.ElementName = El.Name;
		Binding.ElementPath = FUICanvasLogic::BuildElementPath(DesignData, i);
		Binding.ElementType = El.Type;
		Binding.OnClickScript = El.OnClickScript;
		Binding.RootWidgetName = RootForElement->GetFName();
		Binding.ControlWidgetName = ControlWidget ? ControlWidget->GetFName() : NAME_None;
		Binding.TextWidgetName = TextWidget ? TextWidget->GetFName() : NAME_None;
		Binding.VisualWidgetName = VisualWidget ? VisualWidget->GetFName() : NAME_None;
		OutBindings.Add(MoveTemp(Binding));
	}

	return true;
}

UTexture2D* FUICanvasWidgetBuilder::CreateTransientTexture(int32 Width, int32 Height, const TArray<FColor>& Pixels, bool bPixelArt)
{
	if (Width <= 0 || Height <= 0 || Pixels.Num() < Width * Height)
	{
		return nullptr;
	}
	FImage Img(Width, Height, ERawImageFormat::BGRA8, EGammaSpace::sRGB);
	FMemory::Memcpy(Img.RawData.GetData(), Pixels.GetData(), static_cast<SIZE_T>(Width) * Height * sizeof(FColor));
	UTexture2D* Tex = FImageUtils::CreateTexture2DFromImage(Img);
	if (Tex)
	{
		Tex->SRGB = true;
		Tex->Filter = bPixelArt ? TF_Nearest : TF_Bilinear;
		Tex->AddressX = TA_Clamp;
		Tex->AddressY = TA_Clamp;
		Tex->NeverStream = true;
		Tex->UpdateResource();
	}
	return Tex;
}

FString FUICanvasWidgetBuilder::ResolveSpriteFilePathOnDisk(const FString& SourcePath, const FString& BaseDir)
{
	if (SourcePath.IsEmpty())
	{
		return FString();
	}
	const FString Normalized = SourcePath.Replace(TEXT("\\"), TEXT("/"));
	if (FPaths::FileExists(Normalized))
	{
		return Normalized;
	}
	const FString FileName = FPaths::GetCleanFilename(Normalized);
	TArray<FString> Candidates;
	// Project-relative sources: Lienzo UI writes "LienzoUI/Sprites/<file>" (relative to the folder of the .uproject).
	if (FPaths::IsRelative(Normalized))
	{
		Candidates.Add(FPaths::Combine(FPaths::ProjectDir(), Normalized));
	}
	if (!BaseDir.IsEmpty())
	{
		Candidates.Add(FPaths::Combine(BaseDir, Normalized));
		Candidates.Add(FPaths::Combine(BaseDir, FileName));
		Candidates.Add(FPaths::Combine(BaseDir, TEXT("Sprites"), FileName));
		Candidates.Add(FPaths::Combine(FPaths::GetPath(BaseDir), TEXT("Sprites"), FileName));
	}
	// Lienzo UI's sprite folder of this project (also for older designs that still say "Assets/EditorGUI/Sprites/<file>").
	Candidates.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("LienzoUI/Sprites"), FileName));
	if (const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("UICanvas")))
	{
		Candidates.Add(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources/Samples/Sprites"), FileName));
	}
	for (const FString& Candidate : Candidates)
	{
		if (FPaths::FileExists(Candidate))
		{
			return Candidate;
		}
	}
	return FString();
}

UTexture2D* FUICanvasWidgetBuilder::LoadTransientSpriteFromDisk(const FString& SourcePath, const FString& BaseDir, bool bPixelArt)
{
	const FString DiskPath = ResolveSpriteFilePathOnDisk(SourcePath, BaseDir);
	if (DiskPath.IsEmpty())
	{
		UE_LOG(LogUICanvas, Warning, TEXT("UI Canvas sprite not found on disk: %s"), *SourcePath);
		return nullptr;
	}
	FImage Img;
	if (!FImageUtils::LoadImage(*DiskPath, Img))
	{
		UE_LOG(LogUICanvas, Warning, TEXT("UI Canvas failed to decode sprite image: %s"), *DiskPath);
		return nullptr;
	}
	UTexture2D* Tex = FImageUtils::CreateTexture2DFromImage(Img);
	if (Tex)
	{
		Tex->SRGB = true;
		Tex->Filter = bPixelArt ? TF_Nearest : TF_Bilinear;
		Tex->AddressX = TA_Clamp;
		Tex->AddressY = TA_Clamp;
		Tex->NeverStream = true;
		Tex->UpdateResource();
	}
	return Tex;
}
