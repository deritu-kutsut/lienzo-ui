#pragma once

#include "CoreMinimal.h"
#include "Logic/UICanvasTypes.h"
#include "UICanvasWidgetBuilder.generated.h"

class UTexture2D;
class UUICanvasDesign;
class UWidget;
class UWidgetTree;

/** Serializable record linking one design element to its generated UMG widget names inside a WidgetTree. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasElementBinding
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	int32 ElementIndex = INDEX_NONE;

	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	FString ElementName;

	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	FString ElementPath;

	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	EUICanvasElementType ElementType = EUICanvasElementType::Panel;

	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	FString OnClickScript;

	/** Outer widget representing this element (used for visibility toggling). */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	FName RootWidgetName = NAME_None;

	/** Interactive control widget (UButton, USlider, UCheckBox, UEditableTextBox, UComboBoxString). */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	FName ControlWidgetName = NAME_None;

	/** Text widget displaying this element's text, if any. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	FName TextWidgetName = NAME_None;

	/** Visual widget tinted by SetElementColor (UImage, UBorder, UButton, etc.). */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "UI Canvas")
	FName VisualWidgetName = NAME_None;
};

/** Optional texture provider callbacks used when building widgets (allows editor persistent textures or runtime transient textures). */
struct UICANVAS_API FUICanvasBuildContext
{
	/** Optional design asset holding pre-imported sprites, gradients, and fonts. */
	const UUICanvasDesign* DesignAsset = nullptr;

	/** Optional base directory on disk to search for relative sprite paths at runtime. */
	FString SourceDirectory;

	/** Optional transient textures created during runtime build (kept alive by caller). */
	TArray<TObjectPtr<UTexture2D>>* OutTransientTextures = nullptr;
};

/**
 * Constructs a complete UMG UWidgetTree from a FUICanvasDesignData specification.
 * Shared between runtime UUICanvasWidget construction and editor UWidgetBlueprint generation.
 */
struct UICANVAS_API FUICanvasWidgetBuilder
{
	/**
	 * Populates TargetTree->RootWidget and all descendants from DesignData.
	 * Clears any previous RootWidget in TargetTree and fills OutBindings.
	 */
	static bool PopulateWidgetTree(
		UWidgetTree* TargetTree,
		const FUICanvasDesignData& DesignData,
		const FUICanvasBuildContext& Context,
		TArray<FUICanvasElementBinding>& OutBindings);

	/** Creates a transient runtime UTexture2D from BGRA8 pixels (used for runtime gradients and sprites). */
	static UTexture2D* CreateTransientTexture(int32 Width, int32 Height, const TArray<FColor>& Pixels, bool bPixelArt);

	/** Loads a PNG/image file from disk into a transient UTexture2D (used as runtime fallback when not pre-imported). */
	static UTexture2D* LoadTransientSpriteFromDisk(const FString& SourcePath, const FString& BaseDir, bool bPixelArt);

	/** Resolves a sprite path on disk by trying absolute path, BaseDir-relative, sibling Sprites/, and plugin Resources/Samples/Sprites/. */
	static FString ResolveSpriteFilePathOnDisk(const FString& SourcePath, const FString& BaseDir);
};
