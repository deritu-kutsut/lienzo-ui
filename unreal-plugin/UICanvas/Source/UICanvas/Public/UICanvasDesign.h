#pragma once

#include "CoreMinimal.h"
#include "Engine/DataAsset.h"
#include "Logic/UICanvasTypes.h"
#include "UICanvasDesign.generated.h"

class UTexture2D;

/**
 * Imported UI Canvas design asset (editor-gui/ugui/2).
 * Holds the parsed canvas specification, element hierarchy, referenced sprites/gradients,
 * and source JSON path so designs can be rebuilt in the editor or instantiated at runtime.
 */
UCLASS(BlueprintType)
class UICANVAS_API UUICanvasDesign : public UPrimaryDataAsset
{
	GENERATED_BODY()

public:
	/** Parsed design document (canvas metadata + element list). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FUICanvasDesignData Data;

	/** Original JSON file path on disk, used by "Rebuild all designs". */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	FString SourceFilePath;

	/**
	 * Newest modification time (UTC) of the source JSON and of the picture / font files it used, recorded at import.
	 * The Lienzo UI auto-import re-imports the design when one of those files is newer.
	 */
	UPROPERTY(VisibleAnywhere, Category = "UI Canvas")
	FDateTime SourceTimestamp;

	/** Imported sprites keyed by original JSON image.source string (or filename). */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	TMap<FString, TObjectPtr<UTexture2D>> Sprites;

	/** Pre-generated gradient textures keyed by "<ColorHex>_<GradientToHex>". */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	TMap<FString, TObjectPtr<UTexture2D>> Gradients;

	/** Optional font objects keyed by the design's text.font family name. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	TMap<FString, TObjectPtr<UObject>> Fonts;

	/** When true, clicking a button runs its embedded onClick mini-script automatically. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "UI Canvas")
	bool bExecuteEmbeddedOnClickScripts = true;

public:
	/** Parses a JSON string directly into this asset at runtime or in the editor. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool LoadFromJsonString(const FString& JsonText, FString& OutError);

	/** Reads a JSON file from disk and parses it into this asset. */
	UFUNCTION(BlueprintCallable, Category = "UI Canvas")
	bool LoadFromJsonFile(const FString& FilePath, FString& OutError);

	/** Returns the number of elements in the design. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	int32 GetElementCount() const { return Data.Elements.Num(); }

	/** Returns the index of the first element whose Name matches ElementName, or INDEX_NONE. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	int32 FindElementIndexByName(const FString& ElementName) const;

	/** Returns the slash-delimited hierarchy path for the given element index. */
	UFUNCTION(BlueprintPure, Category = "UI Canvas")
	FString GetElementPath(int32 ElementIndex) const;

	/** Resolves a sprite texture by exact source string or filename fallback. */
	UTexture2D* ResolveSprite(const FString& Source) const;

	/** Resolves a pre-generated gradient texture by color hex pair. */
	UTexture2D* ResolveGradient(const FString& ColorHex, const FString& GradientToHex) const;

	/** Builds the lookup key for a gradient texture pair. */
	static FString MakeGradientKey(const FString& ColorHex, const FString& GradientToHex);
};
