#pragma once

#include "CoreMinimal.h"
#include "UICanvasTypes.generated.h"

/** Supported UI Canvas element types imported from editor-gui/ugui/2 designs. */
UENUM(BlueprintType)
enum class EUICanvasElementType : uint8
{
	Empty UMETA(DisplayName = "Empty"),
	Panel UMETA(DisplayName = "Panel"),
	Image UMETA(DisplayName = "Image"),
	Text UMETA(DisplayName = "Text"),
	Button UMETA(DisplayName = "Button"),
	Toggle UMETA(DisplayName = "Toggle"),
	Slider UMETA(DisplayName = "Slider"),
	InputField UMETA(DisplayName = "Input Field"),
	Dropdown UMETA(DisplayName = "Dropdown"),
	ScrollView UMETA(DisplayName = "Scroll View")
};

/** Primitive visual shape of a UI Canvas element. */
UENUM(BlueprintType)
enum class EUICanvasShape : uint8
{
	Rect UMETA(DisplayName = "Rectangle"),
	Ellipse UMETA(DisplayName = "Ellipse")
};

/** Container layout mode matching Unity Horizontal/Vertical/Grid layout groups. */
UENUM(BlueprintType)
enum class EUICanvasLayoutMode : uint8
{
	None = 0 UMETA(DisplayName = "Free (Canvas)"),
	Horizontal = 1 UMETA(DisplayName = "Horizontal"),
	Vertical = 2 UMETA(DisplayName = "Vertical"),
	Grid = 3 UMETA(DisplayName = "Grid")
};

/** Horizontal text alignment. */
UENUM(BlueprintType)
enum class EUICanvasTextAlignH : uint8
{
	Left = 0 UMETA(DisplayName = "Left"),
	Center = 1 UMETA(DisplayName = "Center"),
	Right = 2 UMETA(DisplayName = "Right")
};

/** Vertical text alignment. */
UENUM(BlueprintType)
enum class EUICanvasTextAlignV : uint8
{
	Top = 0 UMETA(DisplayName = "Top"),
	Middle = 1 UMETA(DisplayName = "Middle"),
	Bottom = 2 UMETA(DisplayName = "Bottom")
};

/** Commands supported by the embedded onClick mini-script language. */
UENUM(BlueprintType)
enum class EUICanvasActionOp : uint8
{
	None = 0,
	SetText,
	SetColor,
	Message,
	Hide,
	Show,
	ToggleVisibility
};

/** Parsed command from an element's onClick script. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasActionCommand
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	EUICanvasActionOp Op = EUICanvasActionOp::None;

	/** Target element name (or message text when Op == Message). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Target;

	/** Secondary argument (new text or hex color string). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Value;
};

/** Unity-style RectTransform specification preserved verbatim in the design asset. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasRectSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D AnchorMin = FVector2D(0.5, 0.5);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D AnchorMax = FVector2D(0.5, 0.5);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D Pivot = FVector2D(0.5, 0.5);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D AnchoredPosition = FVector2D::ZeroVector;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D SizeDelta = FVector2D(100.0, 100.0);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float RotationZ = 0.0f;
};

/** Background image, gradient, rounded radius, and sprite source specification. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasImageSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString ColorHex = TEXT("#FFFFFFFF");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString GradientToHex = TEXT("#FFFFFFFF");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Source;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bUseGradient = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bPreserveAspect = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float Radius = 0.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float Alpha = 1.0f;
};

/** Element outline border specification. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasOutlineSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString ColorHex = TEXT("#1E1E28FF");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float Width = 0.0f;
};

/** Element drop-shadow specification. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasShadowSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bEnabled = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString ColorHex = TEXT("#0000006E");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D Offset = FVector2D(6.0, -6.0);
};

/** Element text styling and padding specification. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasTextSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bHasText = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bBold = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bItalic = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bUnderline = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Value;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString ColorHex = TEXT("#14141EFF");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Font;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float FontSize = 32.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	EUICanvasTextAlignH AlignH = EUICanvasTextAlignH::Center;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	EUICanvasTextAlignV AlignV = EUICanvasTextAlignV::Middle;

	/** Padding triplet: Left, Right, Vertical (applied to both Top and Bottom). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float PaddingLeft = 16.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float PaddingRight = 16.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float PaddingVertical = 12.0f;
};

/** Container layout group specification. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasLayoutSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	EUICanvasLayoutMode Mode = EUICanvasLayoutMode::None;

	/** Unity TextAnchor index (0..8: UpperLeft..LowerRight). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	int32 ChildAlignment = 0;

	/** Padding in Left, Right, Top, Bottom order (matching EditorGuiImporter). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float PaddingLeft = 16.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float PaddingRight = 16.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float PaddingTop = 16.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float PaddingBottom = 16.0f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D Spacing = FVector2D(12.0, 12.0);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D CellSize = FVector2D(100.0, 100.0);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bExpandWidth = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bExpandHeight = false;
};

/** Complete specification of a single element in a UI Canvas design. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasElementSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	int32 Id = 0;

	/** Index in FUICanvasDesignData::Elements of the parent element, or -1 for canvas root. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	int32 ParentIndex = -1;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Name = TEXT("Element");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	EUICanvasElementType Type = EUICanvasElementType::Panel;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	EUICanvasShape Shape = EUICanvasShape::Rect;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString OnClickScript;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bActive = true;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bInteractable = true;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bRaycastTarget = true;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bMask = false;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D Size = FVector2D(100.0, 100.0);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasRectSpec Rect;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasImageSpec Image;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasOutlineSpec Outline;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasShadowSpec Shadow;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasTextSpec Text;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasLayoutSpec Layout;

	/** Control value: Slider (0..1), Toggle (>0.5 = checked), Dropdown (selected index). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float Value = 0.5f;

	/** ScrollView inner content height in design pixels. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float ContentHeight = 0.0f;

	/** Dropdown options list. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	TArray<FString> Options;
};

/** Canvas-level configuration from the design JSON. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasCanvasSpec
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Name = TEXT("Canvas");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString ClassName = TEXT("CanvasScreen");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString BackgroundHex = TEXT("#00000000");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FVector2D ReferenceResolution = FVector2D(1920.0, 1080.0);

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	float MatchWidthOrHeight = 0.5f;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bPixelArt = false;
};

/** Full parsed UI Canvas design document. */
USTRUCT(BlueprintType)
struct UICANVAS_API FUICanvasDesignData
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString Format = TEXT("editor-gui/ugui/2");

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasCanvasSpec Canvas;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	TArray<FUICanvasElementSpec> Elements;
};
