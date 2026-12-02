#pragma once

#include "CoreMinimal.h"
#include "Blueprint/UserWidget.h"
#include "Kismet/BlueprintFunctionLibrary.h"
#include "Types/SlateEnums.h"
#include "UICanvasWidgetBuilder.h"
#include "UICanvasWidget.generated.h"

class APlayerController;
class UTexture2D;
class UUICanvasDesign;
class UUICanvasWidget;
class UWidget;

DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FUICanvasElementClickedSignature, const FString&, ElementName);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FUICanvasSliderChangedSignature, const FString&, ElementName, float, Value);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FUICanvasToggleChangedSignature, const FString&, ElementName, bool, bIsChecked);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FUICanvasDropdownChangedSignature, const FString&, ElementName, const FString&, SelectedOption, int32, SelectedIndex);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FUICanvasInputCommittedSignature, const FString&, ElementName, const FText&, Text);
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FUICanvasActionMessageSignature, const FString&, Message);

/** Internal per-control relay object that forwards UMG dynamic delegates with the owning element's name. */
UCLASS()
class UUICanvasControlRelay : public UObject
{
	GENERATED_BODY()

public:
	void Init(UUICanvasWidget* InOwner, int32 InBindingIndex);

	UFUNCTION()
	void HandleButtonClicked();

	UFUNCTION()
	void HandleSliderChanged(float Value);

	UFUNCTION()
	void HandleCheckStateChanged(bool bIsChecked);

	UFUNCTION()
	void HandleDropdownChanged(FString SelectedItem, ESelectInfo::Type SelectionType);

	UFUNCTION()
	void HandleInputCommitted(const FText& Text, ETextCommit::Type CommitMethod);

private:
	UPROPERTY()
	TWeakObjectPtr<UUICanvasWidget> Owner;

	int32 BindingIndex = INDEX_NONE;
};

/**
 * Runtime UMG widget for UI Canvas designs.
 * Works both as a data-driven widget (assign Design or call BuildFromJson) and as the C++ ParentClass
 * of editor-generated UWidgetBlueprint assets (WBP_*), automatically binding interactive controls and
 * exposing a Blueprint/C++ view API equivalent to Unity's generated ViewBase scripts.
 */
UCLASS(BlueprintType, Blueprintable)
class UICANVAS_API UUICanvasWidget : public UUserWidget
{
	GENERATED_BODY()

public:
	/** Design asset that describes this screen (optional if built from JSON or edited directly as a Widget Blueprint). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	TObjectPtr<UUICanvasDesign> Design;

	/** When true, clicking a button also executes its embedded onClick mini-script from the design JSON. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bExecuteEmbeddedOnClickScripts = true;

	/** Element-to-widget name bindings populated by the editor importer or runtime builder. */
	UPROPERTY(VisibleAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	TArray<FUICanvasElementBinding> ElementBindings;

	/** Canvas reference resolution preserved from the imported design. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D ReferenceResolution = FVector2D(1920.0, 1080.0);

	/** Unity CanvasScaler match value (0 = width, 1 = height, 0.5 = balanced). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas", meta = (ClampMin = "0.0", ClampMax = "1.0"))
	float ScaleMatch = 0.5f;

public:
	/** Fired whenever any button element is clicked. */
	UPROPERTY(BlueprintAssignable, Category = "UI Canvas|Events")
	FUICanvasElementClickedSignature OnElementClicked;

	/** Fired whenever any slider element changes value. */
	UPROPERTY(BlueprintAssignable, Category = "UI Canvas|Events")
	FUICanvasSliderChangedSignature OnSliderValueChanged;

	/** Fired whenever any toggle (checkbox) element changes state. */
	UPROPERTY(BlueprintAssignable, Category = "UI Canvas|Events")
	FUICanvasToggleChangedSignature OnToggleChanged;

	/** Fired whenever any dropdown (combo box) element changes selection. */
	UPROPERTY(BlueprintAssignable, Category = "UI Canvas|Events")
	FUICanvasDropdownChangedSignature OnDropdownChanged;

	/** Fired whenever any input field commits text. */
	UPROPERTY(BlueprintAssignable, Category = "UI Canvas|Events")
	FUICanvasInputCommittedSignature OnInputCommitted;

	/** Fired when an embedded onClick script calls mensaje(...) / message(...). */
	UPROPERTY(BlueprintAssignable, Category = "UI Canvas|Events")
	FUICanvasActionMessageSignature OnActionMessage;

public:
	/** Builds the widget tree at runtime from a UUICanvasDesign asset and binds all controls. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool BuildFromDesign(UUICanvasDesign* InDesign);

	/** Parses a JSON string and builds the widget tree at runtime. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool BuildFromJson(const FString& JsonText, const FString& BaseSpriteDirectory = TEXT(""));

	/** Ensures the widget tree exists (building from Design if empty) and binds all interactive controls. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	void EnsureTreeBuilt();

	/** Returns the number of bound design elements. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	int32 GetElementCount() const { return ElementBindings.Num(); }

	/** Finds an element's root UWidget by its design name (case-sensitive first, then case-insensitive). */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	UWidget* FindWidgetByName(const FString& ElementName) const;

	/** Finds an element's root UWidget by its slash-delimited hierarchy path (e.g. "Header/Title"). */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	UWidget* FindWidgetByPath(const FString& ElementPath) const;

	/** Updates the text of a Text, Button, Toggle, Panel label, or InputField element. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SetElementText(const FString& ElementName, const FString& NewText);

	/** Reads the current text of a Text, Button, Toggle, Panel label, or InputField element. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	FString GetElementText(const FString& ElementName) const;

	/** Updates the visual fill/text color of an element. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SetElementColor(const FString& ElementName, const FLinearColor& NewColor);

	/** Shows or hides (collapses) an element by name. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SetElementVisible(const FString& ElementName, bool bVisible);

	/** Returns true when the named element is not Collapsed or Hidden. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	bool IsElementVisible(const FString& ElementName) const;

	/** Toggles an element between Visible and Collapsed; returns the new visibility state. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool ToggleElementVisible(const FString& ElementName);

	/** Sets the value (0..1) of a Slider element. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SetSliderValue(const FString& ElementName, float Value);

	/** Reads the value of a Slider element. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	float GetSliderValue(const FString& ElementName) const;

	/** Sets the checked state of a Toggle element. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SetToggleChecked(const FString& ElementName, bool bChecked);

	/** Reads the checked state of a Toggle element. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	bool IsToggleChecked(const FString& ElementName) const;

	/** Sets the selected option index of a Dropdown element. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SetDropdownIndex(const FString& ElementName, int32 Index);

	/** Reads the selected option index of a Dropdown element. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	int32 GetDropdownIndex(const FString& ElementName) const;

	/** Reads the selected option text of a Dropdown element. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	FString GetDropdownSelectedOption(const FString& ElementName) const;

	/** Sets the text inside an InputField element. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SetInputText(const FString& ElementName, const FString& Text);

	/** Reads the text inside an InputField element. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	FString GetInputText(const FString& ElementName) const;

	/** Programmatically triggers a button element's click handler (delegates + embedded script). */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool SimulateButtonClick(const FString& ElementName);

	/** Executes an editor onClick mini-script against this widget's elements. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	void ExecuteOnClickScript(const FString& Script, const FString& SelfElementName);

	/** Returns the last message emitted by mensaje(...) / message(...). */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	FString GetLastActionMessage() const { return LastActionMessage; }

	/** Returns the reference resolution from the design. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	FVector2D GetReferenceResolution() const { return ReferenceResolution; }

	/** Returns the CanvasScaler match factor from the design. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	float GetScaleMatch() const { return ScaleMatch; }

protected:
	virtual TSharedRef<SWidget> RebuildWidget() override;
	virtual void NativeConstruct() override;
	virtual void NativeDestruct() override;

private:
	friend class UUICanvasControlRelay;

	void BindControlEvents();
	void UnbindControlEvents();
	int32 FindBindingIndexByName(const FString& ElementName) const;
	int32 FindBindingIndexByPath(const FString& ElementPath) const;
	UWidget* ResolveWidgetByFName(FName WidgetName) const;

	void HandleRelayButtonClicked(int32 BindingIndex);
	void HandleRelaySliderChanged(int32 BindingIndex, float Value);
	void HandleRelayToggleChanged(int32 BindingIndex, bool bIsChecked);
	void HandleRelayDropdownChanged(int32 BindingIndex, const FString& SelectedItem);
	void HandleRelayInputCommitted(int32 BindingIndex, const FText& Text);

	UPROPERTY(Transient)
	TArray<TObjectPtr<UUICanvasControlRelay>> ControlRelays;

	UPROPERTY(Transient)
	TArray<TObjectPtr<UTexture2D>> RuntimeTextures;

	UPROPERTY(Transient)
	FString LastActionMessage;

	bool bControlsBound = false;
};

/** Blueprint helpers for spawning UI Canvas screens with one node. */
UCLASS()
class UICANVAS_API UUICanvasBlueprintLibrary : public UBlueprintFunctionLibrary
{
	GENERATED_BODY()

public:
	/** Creates a UUICanvasWidget from a UUICanvasDesign asset (without adding it to viewport). */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas", meta = (WorldContext = "WorldContextObject"))
	static UUICanvasWidget* CreateCanvasWidgetFromDesign(UObject* WorldContextObject, UUICanvasDesign* Design, APlayerController* OwningPlayer = nullptr);

	/** Creates a UUICanvasWidget directly from raw design JSON text (without adding it to viewport). */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas", meta = (WorldContext = "WorldContextObject"))
	static UUICanvasWidget* CreateCanvasWidgetFromJson(UObject* WorldContextObject, const FString& JsonText, APlayerController* OwningPlayer = nullptr);

	/** Creates a UUICanvasWidget from a design asset and immediately adds it to the viewport. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas", meta = (WorldContext = "WorldContextObject"))
	static UUICanvasWidget* ShowDesignOnViewport(UObject* WorldContextObject, UUICanvasDesign* Design, int32 ZOrder = 0, APlayerController* OwningPlayer = nullptr);
};
