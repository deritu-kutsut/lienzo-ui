#pragma once

#include "CoreMinimal.h"
#include "Components/CanvasPanelSlot.h"
#include "Logic/UICanvasTypes.h"
#include "Types/SlateEnums.h"

/**
 * Pure C++ logic for UI Canvas: JSON parsing, color parsing, Unity-to-UMG rect math,
 * layout calculations, onClick mini-script parsing, procedural texture pixel generation,
 * and C++ view stub generation. Has no dependency on any world or editor subsystem.
 */
struct UICANVAS_API FUICanvasLogic
{
	/** Parses an editor-gui/ugui/2 JSON string into FUICanvasDesignData. */
	static bool ParseDesignJson(const FString& JsonText, FUICanvasDesignData& OutDesign, FString& OutError);

	/** Normalizes missing or out-of-range fields on an element specification. */
	static void NormalizeElement(FUICanvasElementSpec& Element);

	/** Converts a Unity element type string (e.g. "Button", "ScrollView") to EUICanvasElementType. */
	static EUICanvasElementType ParseElementType(const FString& TypeString);

	/** Converts an EUICanvasElementType to its canonical string name. */
	static FString ElementTypeToString(EUICanvasElementType Type);

	/**
	 * Parses a hex color string (#RGB, #RGBA, #RRGGBB, or #RRGGBBAA) as sRGB into FLinearColor
	 * and multiplies alpha by AlphaMultiplier. Returns false on invalid input (and sets OutColor to White).
	 */
	static bool ParseHexColor(const FString& Hex, float AlphaMultiplier, FLinearColor& OutColor);

	/**
	 * Converts a Unity Y-up RectTransform specification into Unreal UMG Y-down FAnchorData.
	 * Preserves exact pixel placement for both point-anchored and stretched axes.
	 */
	static FAnchorData ConvertRectToAnchorData(const FUICanvasRectSpec& Rect);

	/** Converts Unity counter-clockwise Z rotation (degrees) into Slate clockwise render angle (degrees). */
	static float ConvertRotationZ(float UnityRotationZ);

	/**
	 * Exact port of Unity CanvasScaler (ScaleWithScreenSize / MatchWidthOrHeight):
	 * Scale = 2 ^ lerp(log2(Viewport.X / Ref.X), log2(Viewport.Y / Ref.Y), Match).
	 */
	static float ComputeCanvasScale(const FVector2D& ViewportSize, const FVector2D& ReferenceResolution, float MatchWidthOrHeight);

	/** Computes how many columns fit in a Unity GridLayoutGroup given container width and layout settings. */
	static int32 ComputeGridColumns(float ContainerWidth, const FUICanvasLayoutSpec& Layout);

	/** Converts Unity TextAnchor (0..8) to Slate horizontal alignment. */
	static EHorizontalAlignment TextAnchorToHorizontalAlignment(int32 UnityTextAnchor);

	/** Converts Unity TextAnchor (0..8) to Slate vertical alignment. */
	static EVerticalAlignment TextAnchorToVerticalAlignment(int32 UnityTextAnchor);

	/** Builds the slash-delimited hierarchy path for element at Index (e.g. "Header/Title"). */
	static FString BuildElementPath(const FUICanvasDesignData& Design, int32 ElementIndex);

	/** Strips diacritics and non-ASCII characters to form a valid PascalCase C++/Blueprint identifier. */
	static FString SanitizePascalIdentifier(const FString& RawName, const FString& Fallback = TEXT("Element"));

	/** Produces a valid camelCase identifier (mirrors Unity ViewBase field naming). */
	static FString SanitizeCamelIdentifier(const FString& RawName, const FString& Fallback = TEXT("element"));

	/** Generates a unique FName for a UWidget inside a WidgetTree using UsedNames. */
	static FName MakeUniqueWidgetName(const FString& PreferredName, TSet<FName>& UsedNames);

	/**
	 * Parses the editor's onClick mini-script into executable commands.
	 * Supports Spanish and English verbs: texto/text, color, mensaje/message,
	 * ocultar/hide, mostrar/show, alternar/toggle, plus `yo`/`self` and `+` string concatenation.
	 */
	static TArray<FUICanvasActionCommand> ParseOnClickScript(const FString& Script, const FString& SelfElementName);

	/** Signed distance to a rounded rectangle centered at the origin with half-extents (HalfW, HalfH) and corner radius R. */
	static float RoundedRectDistance(float Px, float Py, float HalfW, float HalfH, float Radius);

	/** Generates white anti-aliased rounded rectangle pixels (or outline ring when Stroke > 0) in FColor (BGRA8). */
	static void GenerateRoundedRectPixels(float Radius, float Stroke, int32& OutSize, TArray<FColor>& OutPixels);

	/** Generates a white 256x256 anti-aliased circle (or ring of RingPixels width) in FColor (BGRA8). */
	static void GenerateEllipsePixels(int32 RingPixels, int32& OutSize, TArray<FColor>& OutPixels);

	/** Generates a 64x64 diagonal gradient (top-left A to bottom-right B) in FColor (BGRA8). */
	static void GenerateGradientPixels(const FLinearColor& ColorA, const FLinearColor& ColorB, int32& OutSize, TArray<FColor>& OutPixels);

	/** Generates a C++ ViewBase header inheriting from UUICanvasWidget for a design. */
	static FString GenerateViewBaseHeaderCode(const FUICanvasDesignData& Design);

	/** Generates a C++ ViewBase implementation file for a design. */
	static FString GenerateViewBaseSourceCode(const FUICanvasDesignData& Design);

	/** Generates a user-editable C++ View subclass header (created once, never overwritten). */
	static FString GenerateViewSubclassHeaderCode(const FUICanvasDesignData& Design);

	/** Generates a user-editable C++ View subclass source file (created once, never overwritten). */
	static FString GenerateViewSubclassSourceCode(const FUICanvasDesignData& Design);
};
