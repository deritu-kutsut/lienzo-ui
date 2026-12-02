#include "UICanvasDesign.h"

#include "Engine/Texture2D.h"
#include "Logic/UICanvasLogic.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"

bool UUICanvasDesign::LoadFromJsonString(const FString& JsonText, FString& OutError)
{
	return FUICanvasLogic::ParseDesignJson(JsonText, Data, OutError);
}

bool UUICanvasDesign::LoadFromJsonFile(const FString& FilePath, FString& OutError)
{
	FString JsonText;
	if (!FFileHelper::LoadFileToString(JsonText, *FilePath))
	{
		OutError = FString::Printf(TEXT("Could not read design file: %s"), *FilePath);
		return false;
	}
	if (!LoadFromJsonString(JsonText, OutError))
	{
		return false;
	}
	SourceFilePath = FilePath;
	return true;
}

int32 UUICanvasDesign::FindElementIndexByName(const FString& ElementName) const
{
	for (int32 i = 0; i < Data.Elements.Num(); ++i)
	{
		if (Data.Elements[i].Name.Equals(ElementName, ESearchCase::CaseSensitive))
		{
			return i;
		}
	}
	for (int32 i = 0; i < Data.Elements.Num(); ++i)
	{
		if (Data.Elements[i].Name.Equals(ElementName, ESearchCase::IgnoreCase))
		{
			return i;
		}
	}
	return INDEX_NONE;
}

FString UUICanvasDesign::GetElementPath(int32 ElementIndex) const
{
	return FUICanvasLogic::BuildElementPath(Data, ElementIndex);
}

UTexture2D* UUICanvasDesign::ResolveSprite(const FString& Source) const
{
	if (Source.IsEmpty())
	{
		return nullptr;
	}
	if (const TObjectPtr<UTexture2D>* Exact = Sprites.Find(Source))
	{
		return Exact->Get();
	}
	const FString Normalized = Source.Replace(TEXT("\\"), TEXT("/"));
	if (const TObjectPtr<UTexture2D>* NormHit = Sprites.Find(Normalized))
	{
		return NormHit->Get();
	}
	const FString CleanFile = FPaths::GetCleanFilename(Normalized);
	if (const TObjectPtr<UTexture2D>* FileHit = Sprites.Find(CleanFile))
	{
		return FileHit->Get();
	}
	return nullptr;
}

UTexture2D* UUICanvasDesign::ResolveGradient(const FString& ColorHex, const FString& GradientToHex) const
{
	const FString Key = MakeGradientKey(ColorHex, GradientToHex);
	if (const TObjectPtr<UTexture2D>* Hit = Gradients.Find(Key))
	{
		return Hit->Get();
	}
	return nullptr;
}

FString UUICanvasDesign::MakeGradientKey(const FString& ColorHex, const FString& GradientToHex)
{
	return FString::Printf(TEXT("%s_%s"), *ColorHex.ToUpper(), *GradientToHex.ToUpper());
}
