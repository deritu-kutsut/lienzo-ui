#include "UICanvasWidget.h"

#include "Blueprint/WidgetTree.h"
#include "Components/Border.h"
#include "Components/Button.h"
#include "Components/CheckBox.h"
#include "Components/ComboBoxString.h"
#include "Components/EditableTextBox.h"
#include "Components/Image.h"
#include "Components/Slider.h"
#include "Components/TextBlock.h"
#include "Engine/Engine.h"
#include "Engine/Texture2D.h"
#include "Engine/World.h"
#include "GameFramework/PlayerController.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/Paths.h"
#include "UICanvasDesign.h"
#include "UICanvasLog.h"

// ---------------------------------------------------------------- relay

void UUICanvasControlRelay::Init(UUICanvasWidget* InOwner, int32 InBindingIndex)
{
	Owner = InOwner;
	BindingIndex = InBindingIndex;
}

void UUICanvasControlRelay::HandleButtonClicked()
{
	if (UUICanvasWidget* StrongOwner = Owner.Get())
	{
		StrongOwner->HandleRelayButtonClicked(BindingIndex);
	}
}

void UUICanvasControlRelay::HandleSliderChanged(float Value)
{
	if (UUICanvasWidget* StrongOwner = Owner.Get())
	{
		StrongOwner->HandleRelaySliderChanged(BindingIndex, Value);
	}
}

void UUICanvasControlRelay::HandleCheckStateChanged(bool bIsChecked)
{
	if (UUICanvasWidget* StrongOwner = Owner.Get())
	{
		StrongOwner->HandleRelayToggleChanged(BindingIndex, bIsChecked);
	}
}

void UUICanvasControlRelay::HandleDropdownChanged(FString SelectedItem, ESelectInfo::Type SelectionType)
{
	if (UUICanvasWidget* StrongOwner = Owner.Get())
	{
		StrongOwner->HandleRelayDropdownChanged(BindingIndex, SelectedItem);
	}
}

void UUICanvasControlRelay::HandleInputCommitted(const FText& Text, ETextCommit::Type CommitMethod)
{
	if (UUICanvasWidget* StrongOwner = Owner.Get())
	{
		StrongOwner->HandleRelayInputCommitted(BindingIndex, Text);
	}
}

// ---------------------------------------------------------------- widget

bool UUICanvasWidget::BuildFromDesign(UUICanvasDesign* InDesign)
{
	if (!InDesign || !WidgetTree)
	{
		return false;
	}

	UnbindControlEvents();
	RuntimeTextures.Reset();
	Design = InDesign;
	ReferenceResolution = InDesign->Data.Canvas.ReferenceResolution;
	ScaleMatch = InDesign->Data.Canvas.MatchWidthOrHeight;
	bExecuteEmbeddedOnClickScripts = InDesign->bExecuteEmbeddedOnClickScripts;

	FUICanvasBuildContext Context;
	Context.DesignAsset = InDesign;
	Context.SourceDirectory = InDesign->SourceFilePath.IsEmpty() ? FString() : FPaths::GetPath(InDesign->SourceFilePath);
	Context.OutTransientTextures = &RuntimeTextures;

	const bool bBuilt = FUICanvasWidgetBuilder::PopulateWidgetTree(WidgetTree, InDesign->Data, Context, ElementBindings);
	if (bBuilt)
	{
		BindControlEvents();
	}
	return bBuilt;
}

bool UUICanvasWidget::BuildFromJson(const FString& JsonText, const FString& BaseSpriteDirectory)
{
	if (!WidgetTree)
	{
		return false;
	}

	FUICanvasDesignData Parsed;
	FString Error;
	if (!FUICanvasLogic::ParseDesignJson(JsonText, Parsed, Error))
	{
		UE_LOG(LogUICanvas, Warning, TEXT("BuildFromJson failed: %s"), *Error);
		return false;
	}

	UnbindControlEvents();
	RuntimeTextures.Reset();
	Design = nullptr;
	ReferenceResolution = Parsed.Canvas.ReferenceResolution;
	ScaleMatch = Parsed.Canvas.MatchWidthOrHeight;

	FUICanvasBuildContext Context;
	Context.SourceDirectory = BaseSpriteDirectory;
	Context.OutTransientTextures = &RuntimeTextures;

	const bool bBuilt = FUICanvasWidgetBuilder::PopulateWidgetTree(WidgetTree, Parsed, Context, ElementBindings);
	if (bBuilt)
	{
		BindControlEvents();
	}
	return bBuilt;
}

void UUICanvasWidget::EnsureTreeBuilt()
{
	if (WidgetTree && !WidgetTree->RootWidget && Design)
	{
		BuildFromDesign(Design);
	}
	else if (!bControlsBound && ElementBindings.Num() > 0)
	{
		BindControlEvents();
	}
}

TSharedRef<SWidget> UUICanvasWidget::RebuildWidget()
{
	EnsureTreeBuilt();
	return Super::RebuildWidget();
}

void UUICanvasWidget::NativeConstruct()
{
	Super::NativeConstruct();
	EnsureTreeBuilt();
	if (!bControlsBound)
	{
		BindControlEvents();
	}
}

void UUICanvasWidget::NativeDestruct()
{
	UnbindControlEvents();
	Super::NativeDestruct();
}

void UUICanvasWidget::BindControlEvents()
{
	UnbindControlEvents();
	if (!WidgetTree)
	{
		return;
	}

	for (int32 i = 0; i < ElementBindings.Num(); ++i)
	{
		const FUICanvasElementBinding& Binding = ElementBindings[i];
		if (Binding.ControlWidgetName.IsNone())
		{
			continue;
		}
		UWidget* Control = ResolveWidgetByFName(Binding.ControlWidgetName);
		if (!Control)
		{
			continue;
		}

		UUICanvasControlRelay* Relay = nullptr;
		if (UButton* Btn = Cast<UButton>(Control))
		{
			Relay = NewObject<UUICanvasControlRelay>(this);
			Relay->Init(this, i);
			Btn->OnClicked.AddUniqueDynamic(Relay, &UUICanvasControlRelay::HandleButtonClicked);
		}
		else if (USlider* Slider = Cast<USlider>(Control))
		{
			Relay = NewObject<UUICanvasControlRelay>(this);
			Relay->Init(this, i);
			Slider->OnValueChanged.AddUniqueDynamic(Relay, &UUICanvasControlRelay::HandleSliderChanged);
		}
		else if (UCheckBox* Check = Cast<UCheckBox>(Control))
		{
			Relay = NewObject<UUICanvasControlRelay>(this);
			Relay->Init(this, i);
			Check->OnCheckStateChanged.AddUniqueDynamic(Relay, &UUICanvasControlRelay::HandleCheckStateChanged);
		}
		else if (UComboBoxString* Combo = Cast<UComboBoxString>(Control))
		{
			Relay = NewObject<UUICanvasControlRelay>(this);
			Relay->Init(this, i);
			Combo->OnSelectionChanged.AddUniqueDynamic(Relay, &UUICanvasControlRelay::HandleDropdownChanged);
		}
		else if (UEditableTextBox* Input = Cast<UEditableTextBox>(Control))
		{
			Relay = NewObject<UUICanvasControlRelay>(this);
			Relay->Init(this, i);
			Input->OnTextCommitted.AddUniqueDynamic(Relay, &UUICanvasControlRelay::HandleInputCommitted);
		}

		if (Relay)
		{
			ControlRelays.Add(Relay);
		}
	}

	bControlsBound = true;
}

void UUICanvasWidget::UnbindControlEvents()
{
	if (WidgetTree)
	{
		for (const FUICanvasElementBinding& Binding : ElementBindings)
		{
			if (Binding.ControlWidgetName.IsNone())
			{
				continue;
			}
			UWidget* Control = ResolveWidgetByFName(Binding.ControlWidgetName);
			if (!Control)
			{
				continue;
			}
			for (UUICanvasControlRelay* Relay : ControlRelays)
			{
				if (!Relay)
				{
					continue;
				}
				if (UButton* Btn = Cast<UButton>(Control))
				{
					Btn->OnClicked.RemoveDynamic(Relay, &UUICanvasControlRelay::HandleButtonClicked);
				}
				else if (USlider* Slider = Cast<USlider>(Control))
				{
					Slider->OnValueChanged.RemoveDynamic(Relay, &UUICanvasControlRelay::HandleSliderChanged);
				}
				else if (UCheckBox* Check = Cast<UCheckBox>(Control))
				{
					Check->OnCheckStateChanged.RemoveDynamic(Relay, &UUICanvasControlRelay::HandleCheckStateChanged);
				}
				else if (UComboBoxString* Combo = Cast<UComboBoxString>(Control))
				{
					Combo->OnSelectionChanged.RemoveDynamic(Relay, &UUICanvasControlRelay::HandleDropdownChanged);
				}
				else if (UEditableTextBox* Input = Cast<UEditableTextBox>(Control))
				{
					Input->OnTextCommitted.RemoveDynamic(Relay, &UUICanvasControlRelay::HandleInputCommitted);
				}
			}
		}
	}
	ControlRelays.Reset();
	bControlsBound = false;
}

int32 UUICanvasWidget::FindBindingIndexByName(const FString& ElementName) const
{
	for (int32 i = 0; i < ElementBindings.Num(); ++i)
	{
		if (ElementBindings[i].ElementName.Equals(ElementName, ESearchCase::CaseSensitive))
		{
			return i;
		}
	}
	for (int32 i = 0; i < ElementBindings.Num(); ++i)
	{
		if (ElementBindings[i].ElementName.Equals(ElementName, ESearchCase::IgnoreCase))
		{
			return i;
		}
	}
	return INDEX_NONE;
}

int32 UUICanvasWidget::FindBindingIndexByPath(const FString& ElementPath) const
{
	for (int32 i = 0; i < ElementBindings.Num(); ++i)
	{
		if (ElementBindings[i].ElementPath.Equals(ElementPath, ESearchCase::CaseSensitive))
		{
			return i;
		}
	}
	for (int32 i = 0; i < ElementBindings.Num(); ++i)
	{
		if (ElementBindings[i].ElementPath.Equals(ElementPath, ESearchCase::IgnoreCase))
		{
			return i;
		}
	}
	return INDEX_NONE;
}

UWidget* UUICanvasWidget::ResolveWidgetByFName(FName WidgetName) const
{
	if (!WidgetTree || WidgetName.IsNone())
	{
		return nullptr;
	}
	return WidgetTree->FindWidget(WidgetName);
}

UWidget* UUICanvasWidget::FindWidgetByName(const FString& ElementName) const
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	return ElementBindings.IsValidIndex(Idx) ? ResolveWidgetByFName(ElementBindings[Idx].RootWidgetName) : nullptr;
}

UWidget* UUICanvasWidget::FindWidgetByPath(const FString& ElementPath) const
{
	const int32 Idx = FindBindingIndexByPath(ElementPath);
	return ElementBindings.IsValidIndex(Idx) ? ResolveWidgetByFName(ElementBindings[Idx].RootWidgetName) : nullptr;
}

bool UUICanvasWidget::SetElementText(const FString& ElementName, const FString& NewText)
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	const FUICanvasElementBinding& Binding = ElementBindings[Idx];
	if (UTextBlock* Txt = Cast<UTextBlock>(ResolveWidgetByFName(Binding.TextWidgetName)))
	{
		Txt->SetText(FText::FromString(NewText));
		return true;
	}
	if (UEditableTextBox* Input = Cast<UEditableTextBox>(ResolveWidgetByFName(Binding.ControlWidgetName)))
	{
		Input->SetText(FText::FromString(NewText));
		return true;
	}
	return false;
}

FString UUICanvasWidget::GetElementText(const FString& ElementName) const
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return FString();
	}
	const FUICanvasElementBinding& Binding = ElementBindings[Idx];
	if (const UTextBlock* Txt = Cast<UTextBlock>(ResolveWidgetByFName(Binding.TextWidgetName)))
	{
		return Txt->GetText().ToString();
	}
	if (const UEditableTextBox* Input = Cast<UEditableTextBox>(ResolveWidgetByFName(Binding.ControlWidgetName)))
	{
		return Input->GetText().ToString();
	}
	return FString();
}

bool UUICanvasWidget::SetElementColor(const FString& ElementName, const FLinearColor& NewColor)
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	UWidget* Visual = ResolveWidgetByFName(ElementBindings[Idx].VisualWidgetName);
	if (!Visual)
	{
		return false;
	}
	if (UImage* Img = Cast<UImage>(Visual))
	{
		FSlateBrush Brush = Img->GetBrush();
		Brush.TintColor = FSlateColor(NewColor);
		Img->SetBrush(Brush);
		return true;
	}
	if (UBorder* Border = Cast<UBorder>(Visual))
	{
		Border->SetBrushColor(NewColor);
		return true;
	}
	if (UButton* Btn = Cast<UButton>(Visual))
	{
		FButtonStyle Style = Btn->GetStyle();
		Style.Normal.TintColor = FSlateColor(NewColor);
		Style.Hovered.TintColor = FSlateColor(FMath::Lerp(NewColor, FLinearColor::White, 0.14f));
		Style.Pressed.TintColor = FSlateColor(FMath::Lerp(NewColor, FLinearColor::Black, 0.16f));
		Btn->SetStyle(Style);
		return true;
	}
	if (UTextBlock* Txt = Cast<UTextBlock>(Visual))
	{
		Txt->SetColorAndOpacity(FSlateColor(NewColor));
		return true;
	}
	return false;
}

bool UUICanvasWidget::SetElementVisible(const FString& ElementName, bool bVisible)
{
	UWidget* Root = FindWidgetByName(ElementName);
	if (!Root)
	{
		return false;
	}
	Root->SetVisibility(bVisible ? ESlateVisibility::Visible : ESlateVisibility::Collapsed);
	return true;
}

bool UUICanvasWidget::IsElementVisible(const FString& ElementName) const
{
	const UWidget* Root = FindWidgetByName(ElementName);
	if (!Root)
	{
		return false;
	}
	const ESlateVisibility Vis = Root->GetVisibility();
	return Vis != ESlateVisibility::Collapsed && Vis != ESlateVisibility::Hidden;
}

bool UUICanvasWidget::ToggleElementVisible(const FString& ElementName)
{
	const bool bNewVisible = !IsElementVisible(ElementName);
	SetElementVisible(ElementName, bNewVisible);
	return bNewVisible;
}

bool UUICanvasWidget::SetSliderValue(const FString& ElementName, float Value)
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	if (USlider* Slider = Cast<USlider>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		Slider->SetValue(FMath::Clamp(Value, 0.0f, 1.0f));
		return true;
	}
	return false;
}

float UUICanvasWidget::GetSliderValue(const FString& ElementName) const
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return 0.0f;
	}
	if (const USlider* Slider = Cast<USlider>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		return Slider->GetValue();
	}
	return 0.0f;
}

bool UUICanvasWidget::SetToggleChecked(const FString& ElementName, bool bChecked)
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	if (UCheckBox* Check = Cast<UCheckBox>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		Check->SetIsChecked(bChecked);
		return true;
	}
	return false;
}

bool UUICanvasWidget::IsToggleChecked(const FString& ElementName) const
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	if (const UCheckBox* Check = Cast<UCheckBox>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		return Check->IsChecked();
	}
	return false;
}

bool UUICanvasWidget::SetDropdownIndex(const FString& ElementName, int32 Index)
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	if (UComboBoxString* Combo = Cast<UComboBoxString>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		if (Index >= 0 && Index < Combo->GetOptionCount())
		{
			Combo->SetSelectedIndex(Index);
			return true;
		}
	}
	return false;
}

int32 UUICanvasWidget::GetDropdownIndex(const FString& ElementName) const
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return INDEX_NONE;
	}
	if (const UComboBoxString* Combo = Cast<UComboBoxString>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		return Combo->GetSelectedIndex();
	}
	return INDEX_NONE;
}

FString UUICanvasWidget::GetDropdownSelectedOption(const FString& ElementName) const
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return FString();
	}
	if (const UComboBoxString* Combo = Cast<UComboBoxString>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		return Combo->GetSelectedOption();
	}
	return FString();
}

bool UUICanvasWidget::SetInputText(const FString& ElementName, const FString& Text)
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	if (UEditableTextBox* Input = Cast<UEditableTextBox>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		Input->SetText(FText::FromString(Text));
		return true;
	}
	return false;
}

FString UUICanvasWidget::GetInputText(const FString& ElementName) const
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return FString();
	}
	if (const UEditableTextBox* Input = Cast<UEditableTextBox>(ResolveWidgetByFName(ElementBindings[Idx].ControlWidgetName)))
	{
		return Input->GetText().ToString();
	}
	return FString();
}

bool UUICanvasWidget::SimulateButtonClick(const FString& ElementName)
{
	const int32 Idx = FindBindingIndexByName(ElementName);
	if (!ElementBindings.IsValidIndex(Idx))
	{
		return false;
	}
	HandleRelayButtonClicked(Idx);
	return true;
}

void UUICanvasWidget::ExecuteOnClickScript(const FString& Script, const FString& SelfElementName)
{
	const TArray<FUICanvasActionCommand> Commands = FUICanvasLogic::ParseOnClickScript(Script, SelfElementName);
	for (const FUICanvasActionCommand& Cmd : Commands)
	{
		switch (Cmd.Op)
		{
		case EUICanvasActionOp::SetText:
			SetElementText(Cmd.Target, Cmd.Value);
			break;
		case EUICanvasActionOp::SetColor:
		{
			FLinearColor Color;
			if (FUICanvasLogic::ParseHexColor(Cmd.Value, 1.0f, Color))
			{
				SetElementColor(Cmd.Target, Color);
			}
			break;
		}
		case EUICanvasActionOp::Message:
			LastActionMessage = Cmd.Target;
			UE_LOG(LogUICanvas, Log, TEXT("[UI Canvas] %s"), *Cmd.Target);
			OnActionMessage.Broadcast(Cmd.Target);
			break;
		case EUICanvasActionOp::Hide:
			SetElementVisible(Cmd.Target, false);
			break;
		case EUICanvasActionOp::Show:
			SetElementVisible(Cmd.Target, true);
			break;
		case EUICanvasActionOp::ToggleVisibility:
			ToggleElementVisible(Cmd.Target);
			break;
		default:
			break;
		}
	}
}

void UUICanvasWidget::HandleRelayButtonClicked(int32 BindingIndex)
{
	if (!ElementBindings.IsValidIndex(BindingIndex))
	{
		return;
	}
	const FUICanvasElementBinding& Binding = ElementBindings[BindingIndex];
	if (bExecuteEmbeddedOnClickScripts && !Binding.OnClickScript.IsEmpty())
	{
		ExecuteOnClickScript(Binding.OnClickScript, Binding.ElementName);
	}
	OnElementClicked.Broadcast(Binding.ElementName);
}

void UUICanvasWidget::HandleRelaySliderChanged(int32 BindingIndex, float Value)
{
	if (ElementBindings.IsValidIndex(BindingIndex))
	{
		OnSliderValueChanged.Broadcast(ElementBindings[BindingIndex].ElementName, Value);
	}
}

void UUICanvasWidget::HandleRelayToggleChanged(int32 BindingIndex, bool bIsChecked)
{
	if (ElementBindings.IsValidIndex(BindingIndex))
	{
		OnToggleChanged.Broadcast(ElementBindings[BindingIndex].ElementName, bIsChecked);
	}
}

void UUICanvasWidget::HandleRelayDropdownChanged(int32 BindingIndex, const FString& SelectedItem)
{
	if (!ElementBindings.IsValidIndex(BindingIndex))
	{
		return;
	}
	const int32 Index = GetDropdownIndex(ElementBindings[BindingIndex].ElementName);
	OnDropdownChanged.Broadcast(ElementBindings[BindingIndex].ElementName, SelectedItem, Index);
}

void UUICanvasWidget::HandleRelayInputCommitted(int32 BindingIndex, const FText& Text)
{
	if (ElementBindings.IsValidIndex(BindingIndex))
	{
		OnInputCommitted.Broadcast(ElementBindings[BindingIndex].ElementName, Text);
	}
}

// ---------------------------------------------------------------- Blueprint library

UUICanvasWidget* UUICanvasBlueprintLibrary::CreateCanvasWidgetFromDesign(UObject* WorldContextObject, UUICanvasDesign* Design, APlayerController* OwningPlayer)
{
	if (!WorldContextObject || !Design)
	{
		return nullptr;
	}
	UWorld* World = GEngine ? GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull) : nullptr;
	if (!World)
	{
		return nullptr;
	}
	UUICanvasWidget* Widget = OwningPlayer
		? CreateWidget<UUICanvasWidget>(OwningPlayer, UUICanvasWidget::StaticClass())
		: CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
	if (Widget)
	{
		Widget->BuildFromDesign(Design);
	}
	return Widget;
}

UUICanvasWidget* UUICanvasBlueprintLibrary::CreateCanvasWidgetFromJson(UObject* WorldContextObject, const FString& JsonText, APlayerController* OwningPlayer)
{
	if (!WorldContextObject || JsonText.IsEmpty())
	{
		return nullptr;
	}
	UWorld* World = GEngine ? GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull) : nullptr;
	if (!World)
	{
		return nullptr;
	}
	UUICanvasWidget* Widget = OwningPlayer
		? CreateWidget<UUICanvasWidget>(OwningPlayer, UUICanvasWidget::StaticClass())
		: CreateWidget<UUICanvasWidget>(World, UUICanvasWidget::StaticClass());
	if (Widget)
	{
		if (!Widget->BuildFromJson(JsonText))
		{
			return nullptr;
		}
	}
	return Widget;
}

UUICanvasWidget* UUICanvasBlueprintLibrary::ShowDesignOnViewport(UObject* WorldContextObject, UUICanvasDesign* Design, int32 ZOrder, APlayerController* OwningPlayer)
{
	UUICanvasWidget* Widget = CreateCanvasWidgetFromDesign(WorldContextObject, Design, OwningPlayer);
	if (Widget)
	{
		Widget->AddToViewport(ZOrder);
	}
	return Widget;
}
