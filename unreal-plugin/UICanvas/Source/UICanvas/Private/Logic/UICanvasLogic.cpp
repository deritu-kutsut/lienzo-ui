#include "Logic/UICanvasLogic.h"

#include "Dom/JsonObject.h"
#include "Dom/JsonValue.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"

namespace UICanvasLogicInternal
{
	FVector2D ReadVec2(const TSharedPtr<FJsonObject>& Obj, const TCHAR* Field, const FVector2D& Fallback)
	{
		if (!Obj.IsValid())
		{
			return Fallback;
		}
		const TArray<TSharedPtr<FJsonValue>>* Arr = nullptr;
		if (!Obj->TryGetArrayField(Field, Arr) || !Arr || Arr->Num() < 2)
		{
			return Fallback;
		}
		double X = Fallback.X;
		double Y = Fallback.Y;
		if ((*Arr)[0].IsValid()) { (*Arr)[0]->TryGetNumber(X); }
		if ((*Arr)[1].IsValid()) { (*Arr)[1]->TryGetNumber(Y); }
		return FVector2D(X, Y);
	}

	float ReadFloatAt(const TArray<TSharedPtr<FJsonValue>>* Arr, int32 Index, float Fallback)
	{
		if (!Arr || !Arr->IsValidIndex(Index) || !(*Arr)[Index].IsValid())
		{
			return Fallback;
		}
		double Val = Fallback;
		(*Arr)[Index]->TryGetNumber(Val);
		return static_cast<float>(Val);
	}

	int32 HexDigit(TCHAR Ch)
	{
		if (Ch >= TEXT('0') && Ch <= TEXT('9')) { return Ch - TEXT('0'); }
		if (Ch >= TEXT('a') && Ch <= TEXT('f')) { return 10 + (Ch - TEXT('a')); }
		if (Ch >= TEXT('A') && Ch <= TEXT('F')) { return 10 + (Ch - TEXT('A')); }
		return -1;
	}

	/** Removes common Latin accents so Spanish/European design element names become clean ASCII identifiers. */
	TCHAR FoldDiacritic(TCHAR Ch)
	{
		switch (Ch)
		{
		case 0x00E1: case 0x00E0: case 0x00E4: case 0x00E2: case 0x00E3: return TEXT('a');
		case 0x00C1: case 0x00C0: case 0x00C4: case 0x00C2: case 0x00C3: return TEXT('A');
		case 0x00E9: case 0x00E8: case 0x00EB: case 0x00EA: return TEXT('e');
		case 0x00C9: case 0x00C8: case 0x00CB: case 0x00CA: return TEXT('E');
		case 0x00ED: case 0x00EC: case 0x00EF: case 0x00EE: return TEXT('i');
		case 0x00CD: case 0x00CC: case 0x00CF: case 0x00CE: return TEXT('I');
		case 0x00F3: case 0x00F2: case 0x00F6: case 0x00F4: case 0x00F5: return TEXT('o');
		case 0x00D3: case 0x00D2: case 0x00D6: case 0x00D4: case 0x00D5: return TEXT('O');
		case 0x00FA: case 0x00F9: case 0x00FC: case 0x00FB: return TEXT('u');
		case 0x00DA: case 0x00D9: case 0x00DC: case 0x00DB: return TEXT('U');
		case 0x00F1: return TEXT('n');
		case 0x00D1: return TEXT('N');
		case 0x00E7: return TEXT('c');
		case 0x00C7: return TEXT('C');
		default: return Ch;
		}
	}

	/** Splits a comma-separated argument list while respecting quoted string literals. */
	TArray<FString> SplitArgs(const FString& ArgList)
	{
		TArray<FString> Result;
		FString Current;
		bool bInQuotes = false;
		bool bEscaped = false;
		for (int32 i = 0; i < ArgList.Len(); ++i)
		{
			const TCHAR Ch = ArgList[i];
			if (bEscaped)
			{
				Current.AppendChar(Ch);
				bEscaped = false;
				continue;
			}
			if (Ch == TEXT('\\') && bInQuotes)
			{
				Current.AppendChar(Ch);
				bEscaped = true;
				continue;
			}
			if (Ch == TEXT('"'))
			{
				bInQuotes = !bInQuotes;
				Current.AppendChar(Ch);
				continue;
			}
			if (Ch == TEXT(',') && !bInQuotes)
			{
				Result.Add(Current.TrimStartAndEnd());
				Current.Empty();
				continue;
			}
			Current.AppendChar(Ch);
		}
		const FString Trimmed = Current.TrimStartAndEnd();
		if (!Trimmed.IsEmpty())
		{
			Result.Add(Trimmed);
		}
		return Result;
	}

	/** Evaluates a simple string expression supporting quoted literals, `yo`/`self`, and `+` concatenation. */
	FString EvaluateStringExpr(const FString& Expr, const FString& SelfName)
	{
		FString Out;
		int32 i = 0;
		const int32 Len = Expr.Len();
		while (i < Len)
		{
			while (i < Len && (FChar::IsWhitespace(Expr[i]) || Expr[i] == TEXT('+')))
			{
				++i;
			}
			if (i >= Len)
			{
				break;
			}
			if (Expr[i] == TEXT('"'))
			{
				++i;
				while (i < Len && Expr[i] != TEXT('"'))
				{
					if (Expr[i] == TEXT('\\') && i + 1 < Len)
					{
						++i;
						switch (Expr[i])
						{
						case TEXT('n'): Out.AppendChar(TEXT('\n')); break;
						case TEXT('t'): Out.AppendChar(TEXT('\t')); break;
						case TEXT('"'): Out.AppendChar(TEXT('"')); break;
						case TEXT('\\'): Out.AppendChar(TEXT('\\')); break;
						default: Out.AppendChar(Expr[i]); break;
						}
					}
					else
					{
						Out.AppendChar(Expr[i]);
					}
					++i;
				}
				if (i < Len && Expr[i] == TEXT('"'))
				{
					++i;
				}
			}
			else
			{
				const int32 Start = i;
				while (i < Len && !FChar::IsWhitespace(Expr[i]) && Expr[i] != TEXT('+'))
				{
					++i;
				}
				const FString Token = Expr.Mid(Start, i - Start);
				if (Token.Equals(TEXT("yo"), ESearchCase::IgnoreCase) || Token.Equals(TEXT("self"), ESearchCase::IgnoreCase))
				{
					Out += SelfName;
				}
				else
				{
					Out += Token;
				}
			}
		}
		return Out;
	}

	/** Splits script statements on ';' or newlines outside quotes. */
	TArray<FString> SplitStatements(const FString& Script)
	{
		TArray<FString> Statements;
		FString Current;
		bool bInQuotes = false;
		bool bEscaped = false;
		for (int32 i = 0; i < Script.Len(); ++i)
		{
			const TCHAR Ch = Script[i];
			if (bEscaped)
			{
				Current.AppendChar(Ch);
				bEscaped = false;
				continue;
			}
			if (Ch == TEXT('\\') && bInQuotes)
			{
				Current.AppendChar(Ch);
				bEscaped = true;
				continue;
			}
			if (Ch == TEXT('"'))
			{
				bInQuotes = !bInQuotes;
				Current.AppendChar(Ch);
				continue;
			}
			if (!bInQuotes && (Ch == TEXT(';') || Ch == TEXT('\n') || Ch == TEXT('\r')))
			{
				const FString Trimmed = Current.TrimStartAndEnd();
				if (!Trimmed.IsEmpty())
				{
					Statements.Add(Trimmed);
				}
				Current.Empty();
				continue;
			}
			Current.AppendChar(Ch);
		}
		const FString Trimmed = Current.TrimStartAndEnd();
		if (!Trimmed.IsEmpty())
		{
			Statements.Add(Trimmed);
		}
		return Statements;
	}
}

bool FUICanvasLogic::ParseDesignJson(const FString& JsonText, FUICanvasDesignData& OutDesign, FString& OutError)
{
	OutDesign = FUICanvasDesignData();
	OutError.Empty();

	if (JsonText.TrimStartAndEnd().IsEmpty())
	{
		OutError = TEXT("Design JSON is empty.");
		return false;
	}

	TSharedPtr<FJsonObject> Root;
	const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonText);
	if (!FJsonSerializer::Deserialize(Reader, Root) || !Root.IsValid())
	{
		OutError = TEXT("Failed to parse JSON document.");
		return false;
	}

	Root->TryGetStringField(TEXT("format"), OutDesign.Format);
	if (OutDesign.Format.IsEmpty())
	{
		OutDesign.Format = TEXT("editor-gui/ugui/2");
	}

	const TSharedPtr<FJsonObject>* CanvasObj = nullptr;
	if (Root->TryGetObjectField(TEXT("canvas"), CanvasObj) && CanvasObj && CanvasObj->IsValid())
	{
		const TSharedPtr<FJsonObject>& Cv = *CanvasObj;
		Cv->TryGetStringField(TEXT("name"), OutDesign.Canvas.Name);
		Cv->TryGetStringField(TEXT("className"), OutDesign.Canvas.ClassName);
		Cv->TryGetStringField(TEXT("background"), OutDesign.Canvas.BackgroundHex);
		OutDesign.Canvas.ReferenceResolution = UICanvasLogicInternal::ReadVec2(Cv, TEXT("referenceResolution"), FVector2D(1920.0, 1080.0));
		double MatchVal = 0.5;
		if (Cv->TryGetNumberField(TEXT("match"), MatchVal))
		{
			OutDesign.Canvas.MatchWidthOrHeight = FMath::Clamp(static_cast<float>(MatchVal), 0.0f, 1.0f);
		}
		Cv->TryGetBoolField(TEXT("pixelArt"), OutDesign.Canvas.bPixelArt);
	}

	if (OutDesign.Canvas.Name.IsEmpty())
	{
		OutDesign.Canvas.Name = TEXT("Canvas");
	}
	if (OutDesign.Canvas.ClassName.IsEmpty())
	{
		OutDesign.Canvas.ClassName = SanitizePascalIdentifier(OutDesign.Canvas.Name, TEXT("CanvasScreen"));
	}

	const TArray<TSharedPtr<FJsonValue>>* ElementsArr = nullptr;
	if (Root->TryGetArrayField(TEXT("elements"), ElementsArr) && ElementsArr)
	{
		OutDesign.Elements.Reserve(ElementsArr->Num());
		for (int32 i = 0; i < ElementsArr->Num(); ++i)
		{
			const TSharedPtr<FJsonValue>& Val = (*ElementsArr)[i];
			const TSharedPtr<FJsonObject> ElObj = Val.IsValid() ? Val->AsObject() : nullptr;
			if (!ElObj.IsValid())
			{
				continue;
			}

			FUICanvasElementSpec El;
			ElObj->TryGetNumberField(TEXT("id"), El.Id);
			if (!ElObj->TryGetNumberField(TEXT("parent"), El.ParentIndex))
			{
				El.ParentIndex = -1;
			}
			ElObj->TryGetStringField(TEXT("name"), El.Name);
			FString TypeStr;
			if (ElObj->TryGetStringField(TEXT("type"), TypeStr))
			{
				El.Type = ParseElementType(TypeStr);
			}
			FString ShapeStr;
			if (ElObj->TryGetStringField(TEXT("shape"), ShapeStr) && ShapeStr.Equals(TEXT("ellipse"), ESearchCase::IgnoreCase))
			{
				El.Shape = EUICanvasShape::Ellipse;
			}
			ElObj->TryGetStringField(TEXT("onClick"), El.OnClickScript);
			ElObj->TryGetBoolField(TEXT("active"), El.bActive);
			ElObj->TryGetBoolField(TEXT("interactable"), El.bInteractable);
			ElObj->TryGetBoolField(TEXT("raycastTarget"), El.bRaycastTarget);
			ElObj->TryGetBoolField(TEXT("mask"), El.bMask);
			El.Size = UICanvasLogicInternal::ReadVec2(ElObj, TEXT("size"), FVector2D(100.0, 100.0));

			double NumVal = 0.5;
			if (ElObj->TryGetNumberField(TEXT("value"), NumVal))
			{
				El.Value = static_cast<float>(NumVal);
			}
			double ContentH = 0.0;
			if (ElObj->TryGetNumberField(TEXT("contentHeight"), ContentH))
			{
				El.ContentHeight = static_cast<float>(ContentH);
			}

			const TArray<TSharedPtr<FJsonValue>>* OptsArr = nullptr;
			if (ElObj->TryGetArrayField(TEXT("options"), OptsArr) && OptsArr)
			{
				for (const TSharedPtr<FJsonValue>& OptVal : *OptsArr)
				{
					FString OptStr;
					if (OptVal.IsValid() && OptVal->TryGetString(OptStr))
					{
						El.Options.Add(OptStr);
					}
				}
			}

			const TSharedPtr<FJsonObject>* RectObj = nullptr;
			if (ElObj->TryGetObjectField(TEXT("rect"), RectObj) && RectObj && RectObj->IsValid())
			{
				const TSharedPtr<FJsonObject>& R = *RectObj;
				El.Rect.AnchorMin = UICanvasLogicInternal::ReadVec2(R, TEXT("anchorMin"), FVector2D(0.5, 0.5));
				El.Rect.AnchorMax = UICanvasLogicInternal::ReadVec2(R, TEXT("anchorMax"), FVector2D(0.5, 0.5));
				El.Rect.Pivot = UICanvasLogicInternal::ReadVec2(R, TEXT("pivot"), FVector2D(0.5, 0.5));
				El.Rect.AnchoredPosition = UICanvasLogicInternal::ReadVec2(R, TEXT("anchoredPosition"), FVector2D::ZeroVector);
				El.Rect.SizeDelta = UICanvasLogicInternal::ReadVec2(R, TEXT("sizeDelta"), FVector2D(100.0, 100.0));
				double RotZ = 0.0;
				if (R->TryGetNumberField(TEXT("rotationZ"), RotZ))
				{
					El.Rect.RotationZ = static_cast<float>(RotZ);
				}
			}

			const TSharedPtr<FJsonObject>* ImgObj = nullptr;
			if (ElObj->TryGetObjectField(TEXT("image"), ImgObj) && ImgObj && ImgObj->IsValid())
			{
				const TSharedPtr<FJsonObject>& Im = *ImgObj;
				Im->TryGetStringField(TEXT("color"), El.Image.ColorHex);
				Im->TryGetStringField(TEXT("gradientTo"), El.Image.GradientToHex);
				Im->TryGetStringField(TEXT("source"), El.Image.Source);
				Im->TryGetBoolField(TEXT("useGradient"), El.Image.bUseGradient);
				Im->TryGetBoolField(TEXT("preserveAspect"), El.Image.bPreserveAspect);
				double RadiusVal = 0.0;
				if (Im->TryGetNumberField(TEXT("radius"), RadiusVal))
				{
					El.Image.Radius = static_cast<float>(RadiusVal);
				}
				double AlphaVal = 1.0;
				if (Im->TryGetNumberField(TEXT("alpha"), AlphaVal))
				{
					El.Image.Alpha = static_cast<float>(AlphaVal);
				}
			}

			const TSharedPtr<FJsonObject>* OutlObj = nullptr;
			if (ElObj->TryGetObjectField(TEXT("outline"), OutlObj) && OutlObj && OutlObj->IsValid())
			{
				const TSharedPtr<FJsonObject>& O = *OutlObj;
				O->TryGetStringField(TEXT("color"), El.Outline.ColorHex);
				double W = 0.0;
				if (O->TryGetNumberField(TEXT("width"), W))
				{
					El.Outline.Width = static_cast<float>(W);
				}
			}

			const TSharedPtr<FJsonObject>* ShadObj = nullptr;
			if (ElObj->TryGetObjectField(TEXT("shadow"), ShadObj) && ShadObj && ShadObj->IsValid())
			{
				const TSharedPtr<FJsonObject>& S = *ShadObj;
				S->TryGetBoolField(TEXT("enabled"), El.Shadow.bEnabled);
				S->TryGetStringField(TEXT("color"), El.Shadow.ColorHex);
				El.Shadow.Offset = UICanvasLogicInternal::ReadVec2(S, TEXT("offset"), FVector2D(6.0, -6.0));
			}

			const TSharedPtr<FJsonObject>* TxtObj = nullptr;
			if (ElObj->TryGetObjectField(TEXT("text"), TxtObj) && TxtObj && TxtObj->IsValid())
			{
				const TSharedPtr<FJsonObject>& T = *TxtObj;
				T->TryGetBoolField(TEXT("hasText"), El.Text.bHasText);
				T->TryGetBoolField(TEXT("bold"), El.Text.bBold);
				T->TryGetBoolField(TEXT("italic"), El.Text.bItalic);
				T->TryGetBoolField(TEXT("underline"), El.Text.bUnderline);
				T->TryGetStringField(TEXT("value"), El.Text.Value);
				T->TryGetStringField(TEXT("color"), El.Text.ColorHex);
				T->TryGetStringField(TEXT("font"), El.Text.Font);
				double FontSz = 32.0;
				if (T->TryGetNumberField(TEXT("fontSize"), FontSz))
				{
					El.Text.FontSize = static_cast<float>(FontSz);
				}
				int32 AlignH = 1;
				if (T->TryGetNumberField(TEXT("alignH"), AlignH))
				{
					El.Text.AlignH = static_cast<EUICanvasTextAlignH>(FMath::Clamp(AlignH, 0, 2));
				}
				int32 AlignV = 1;
				if (T->TryGetNumberField(TEXT("alignV"), AlignV))
				{
					El.Text.AlignV = static_cast<EUICanvasTextAlignV>(FMath::Clamp(AlignV, 0, 2));
				}
				const TArray<TSharedPtr<FJsonValue>>* PadArr = nullptr;
				if (T->TryGetArrayField(TEXT("padding"), PadArr) && PadArr)
				{
					El.Text.PaddingLeft = UICanvasLogicInternal::ReadFloatAt(PadArr, 0, 0.0f);
					El.Text.PaddingRight = UICanvasLogicInternal::ReadFloatAt(PadArr, 1, 0.0f);
					El.Text.PaddingVertical = UICanvasLogicInternal::ReadFloatAt(PadArr, 2, 0.0f);
				}
			}

			const TSharedPtr<FJsonObject>* LayObj = nullptr;
			if (ElObj->TryGetObjectField(TEXT("layout"), LayObj) && LayObj && LayObj->IsValid())
			{
				const TSharedPtr<FJsonObject>& L = *LayObj;
				int32 ModeInt = 0;
				if (L->TryGetNumberField(TEXT("mode"), ModeInt))
				{
					El.Layout.Mode = static_cast<EUICanvasLayoutMode>(FMath::Clamp(ModeInt, 0, 3));
				}
				L->TryGetNumberField(TEXT("childAlignment"), El.Layout.ChildAlignment);
				L->TryGetBoolField(TEXT("expandWidth"), El.Layout.bExpandWidth);
				L->TryGetBoolField(TEXT("expandHeight"), El.Layout.bExpandHeight);
				El.Layout.Spacing = UICanvasLogicInternal::ReadVec2(L, TEXT("spacing"), FVector2D::ZeroVector);
				El.Layout.CellSize = UICanvasLogicInternal::ReadVec2(L, TEXT("cellSize"), FVector2D(100.0, 100.0));
				const TArray<TSharedPtr<FJsonValue>>* PadArr = nullptr;
				if (L->TryGetArrayField(TEXT("padding"), PadArr) && PadArr)
				{
					El.Layout.PaddingLeft = UICanvasLogicInternal::ReadFloatAt(PadArr, 0, 0.0f);
					El.Layout.PaddingRight = UICanvasLogicInternal::ReadFloatAt(PadArr, 1, 0.0f);
					El.Layout.PaddingTop = UICanvasLogicInternal::ReadFloatAt(PadArr, 2, 0.0f);
					El.Layout.PaddingBottom = UICanvasLogicInternal::ReadFloatAt(PadArr, 3, 0.0f);
				}
			}

			NormalizeElement(El);
			OutDesign.Elements.Add(MoveTemp(El));
		}
	}

	return true;
}

void FUICanvasLogic::NormalizeElement(FUICanvasElementSpec& Element)
{
	if (Element.Name.IsEmpty())
	{
		Element.Name = TEXT("Element");
	}
	if (Element.Size.X <= 0.0)
	{
		Element.Size.X = 100.0;
	}
	if (Element.Size.Y <= 0.0)
	{
		Element.Size.Y = 100.0;
	}
	Element.Image.Alpha = FMath::Clamp(Element.Image.Alpha, 0.0f, 1.0f);
	Element.Image.Radius = FMath::Max(0.0f, Element.Image.Radius);
	Element.Outline.Width = FMath::Max(0.0f, Element.Outline.Width);
	Element.Text.FontSize = FMath::Max(1.0f, Element.Text.FontSize);
	Element.Layout.ChildAlignment = FMath::Clamp(Element.Layout.ChildAlignment, 0, 8);
}

EUICanvasElementType FUICanvasLogic::ParseElementType(const FString& TypeString)
{
	if (TypeString.Equals(TEXT("Empty"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Empty; }
	if (TypeString.Equals(TEXT("Panel"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Panel; }
	if (TypeString.Equals(TEXT("Image"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Image; }
	if (TypeString.Equals(TEXT("Text"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Text; }
	if (TypeString.Equals(TEXT("Button"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Button; }
	if (TypeString.Equals(TEXT("Toggle"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Toggle; }
	if (TypeString.Equals(TEXT("Slider"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Slider; }
	if (TypeString.Equals(TEXT("InputField"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::InputField; }
	if (TypeString.Equals(TEXT("Dropdown"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::Dropdown; }
	if (TypeString.Equals(TEXT("ScrollView"), ESearchCase::IgnoreCase)) { return EUICanvasElementType::ScrollView; }
	return EUICanvasElementType::Panel;
}

FString FUICanvasLogic::ElementTypeToString(EUICanvasElementType Type)
{
	switch (Type)
	{
	case EUICanvasElementType::Empty: return TEXT("Empty");
	case EUICanvasElementType::Panel: return TEXT("Panel");
	case EUICanvasElementType::Image: return TEXT("Image");
	case EUICanvasElementType::Text: return TEXT("Text");
	case EUICanvasElementType::Button: return TEXT("Button");
	case EUICanvasElementType::Toggle: return TEXT("Toggle");
	case EUICanvasElementType::Slider: return TEXT("Slider");
	case EUICanvasElementType::InputField: return TEXT("InputField");
	case EUICanvasElementType::Dropdown: return TEXT("Dropdown");
	case EUICanvasElementType::ScrollView: return TEXT("ScrollView");
	default: return TEXT("Panel");
	}
}

bool FUICanvasLogic::ParseHexColor(const FString& Hex, float AlphaMultiplier, FLinearColor& OutColor)
{
	OutColor = FLinearColor(1.0f, 1.0f, 1.0f, FMath::Clamp(AlphaMultiplier, 0.0f, 1.0f));
	FString Clean = Hex.TrimStartAndEnd();
	if (Clean.StartsWith(TEXT("#")))
	{
		Clean.RightChopInline(1);
	}

	uint8 R = 255, G = 255, B = 255, A = 255;
	if (Clean.Len() == 3 || Clean.Len() == 4)
	{
		const int32 d0 = UICanvasLogicInternal::HexDigit(Clean[0]);
		const int32 d1 = UICanvasLogicInternal::HexDigit(Clean[1]);
		const int32 d2 = UICanvasLogicInternal::HexDigit(Clean[2]);
		const int32 d3 = Clean.Len() == 4 ? UICanvasLogicInternal::HexDigit(Clean[3]) : 15;
		if (d0 < 0 || d1 < 0 || d2 < 0 || d3 < 0)
		{
			return false;
		}
		R = static_cast<uint8>(d0 * 17);
		G = static_cast<uint8>(d1 * 17);
		B = static_cast<uint8>(d2 * 17);
		A = static_cast<uint8>(d3 * 17);
	}
	else if (Clean.Len() == 6 || Clean.Len() == 8)
	{
		int32 Digits[8] = { 15, 15, 15, 15, 15, 15, 15, 15 };
		for (int32 i = 0; i < Clean.Len(); ++i)
		{
			Digits[i] = UICanvasLogicInternal::HexDigit(Clean[i]);
			if (Digits[i] < 0)
			{
				return false;
			}
		}
		R = static_cast<uint8>((Digits[0] << 4) | Digits[1]);
		G = static_cast<uint8>((Digits[2] << 4) | Digits[3]);
		B = static_cast<uint8>((Digits[4] << 4) | Digits[5]);
		A = static_cast<uint8>((Digits[6] << 4) | Digits[7]);
	}
	else
	{
		return false;
	}

	OutColor = FLinearColor::FromSRGBColor(FColor(R, G, B, A));
	OutColor.A *= FMath::Clamp(AlphaMultiplier, 0.0f, 1.0f);
	return true;
}

FAnchorData FUICanvasLogic::ConvertRectToAnchorData(const FUICanvasRectSpec& Rect)
{
	FAnchorData Data;
	const float Ax0 = static_cast<float>(Rect.AnchorMin.X);
	const float Ay0 = static_cast<float>(Rect.AnchorMin.Y);
	const float Ax1 = static_cast<float>(Rect.AnchorMax.X);
	const float Ay1 = static_cast<float>(Rect.AnchorMax.Y);
	const float Px = static_cast<float>(Rect.Pivot.X);
	const float Py = static_cast<float>(Rect.Pivot.Y);
	const float PosX = static_cast<float>(Rect.AnchoredPosition.X);
	const float PosY = static_cast<float>(Rect.AnchoredPosition.Y);
	const float SizeX = static_cast<float>(Rect.SizeDelta.X);
	const float SizeY = static_cast<float>(Rect.SizeDelta.Y);

	// Unity is Y-up (0 = bottom, 1 = top); UMG is Y-down (0 = top, 1 = bottom).
	Data.Anchors.Minimum = FVector2D(Ax0, 1.0f - Ay1);
	Data.Anchors.Maximum = FVector2D(Ax1, 1.0f - Ay0);
	Data.Alignment = FVector2D(Px, 1.0f - Py);

	const bool bStretchX = !FMath::IsNearlyEqual(Ax0, Ax1, KINDA_SMALL_NUMBER);
	const bool bStretchY = !FMath::IsNearlyEqual(Ay0, Ay1, KINDA_SMALL_NUMBER);

	if (bStretchX)
	{
		const float OffsetMinX = PosX - SizeX * Px;
		const float OffsetMaxX = PosX + SizeX * (1.0f - Px);
		Data.Offsets.Left = OffsetMinX;
		Data.Offsets.Right = -OffsetMaxX;
	}
	else
	{
		Data.Offsets.Left = PosX;
		Data.Offsets.Right = SizeX;
	}

	if (bStretchY)
	{
		const float OffsetMinY = PosY - SizeY * Py;
		const float OffsetMaxY = PosY + SizeY * (1.0f - Py);
		Data.Offsets.Top = -OffsetMaxY;
		Data.Offsets.Bottom = OffsetMinY;
	}
	else
	{
		Data.Offsets.Top = -PosY;
		Data.Offsets.Bottom = SizeY;
	}

	return Data;
}

float FUICanvasLogic::ConvertRotationZ(float UnityRotationZ)
{
	return -UnityRotationZ;
}

float FUICanvasLogic::ComputeCanvasScale(const FVector2D& ViewportSize, const FVector2D& ReferenceResolution, float MatchWidthOrHeight)
{
	const double RefW = FMath::Max(1.0, ReferenceResolution.X);
	const double RefH = FMath::Max(1.0, ReferenceResolution.Y);
	const double ViewW = FMath::Max(1.0, ViewportSize.X);
	const double ViewH = FMath::Max(1.0, ViewportSize.Y);
	const double LogW = FMath::Log2(ViewW / RefW);
	const double LogH = FMath::Log2(ViewH / RefH);
	const double Match = FMath::Clamp(static_cast<double>(MatchWidthOrHeight), 0.0, 1.0);
	return static_cast<float>(FMath::Pow(2.0, FMath::Lerp(LogW, LogH, Match)));
}

int32 FUICanvasLogic::ComputeGridColumns(float ContainerWidth, const FUICanvasLayoutSpec& Layout)
{
	const float Available = ContainerWidth - Layout.PaddingLeft - Layout.PaddingRight;
	const float CellW = FMath::Max(1.0f, static_cast<float>(Layout.CellSize.X));
	const float SpaceX = FMath::Max(0.0f, static_cast<float>(Layout.Spacing.X));
	if (Available <= CellW)
	{
		return 1;
	}
	return FMath::Max(1, FMath::FloorToInt((Available + SpaceX + 0.01f) / (CellW + SpaceX)));
}

EHorizontalAlignment FUICanvasLogic::TextAnchorToHorizontalAlignment(int32 UnityTextAnchor)
{
	const int32 Col = FMath::Clamp(UnityTextAnchor, 0, 8) % 3;
	switch (Col)
	{
	case 0: return HAlign_Left;
	case 1: return HAlign_Center;
	default: return HAlign_Right;
	}
}

EVerticalAlignment FUICanvasLogic::TextAnchorToVerticalAlignment(int32 UnityTextAnchor)
{
	const int32 Row = FMath::Clamp(UnityTextAnchor, 0, 8) / 3;
	switch (Row)
	{
	case 0: return VAlign_Top;
	case 1: return VAlign_Center;
	default: return VAlign_Bottom;
	}
}

FString FUICanvasLogic::BuildElementPath(const FUICanvasDesignData& Design, int32 ElementIndex)
{
	if (!Design.Elements.IsValidIndex(ElementIndex))
	{
		return FString();
	}

	TArray<FString> Parts;
	TSet<int32> Visited;
	int32 Cursor = ElementIndex;
	while (Design.Elements.IsValidIndex(Cursor) && !Visited.Contains(Cursor))
	{
		Visited.Add(Cursor);
		Parts.Add(Design.Elements[Cursor].Name);
		Cursor = Design.Elements[Cursor].ParentIndex;
	}

	FString Path;
	for (int32 i = Parts.Num() - 1; i >= 0; --i)
	{
		if (!Path.IsEmpty())
		{
			Path.AppendChar(TEXT('/'));
		}
		Path += Parts[i];
	}
	return Path;
}

FString FUICanvasLogic::SanitizePascalIdentifier(const FString& RawName, const FString& Fallback)
{
	FString Out;
	bool bCapNext = true;
	for (int32 i = 0; i < RawName.Len(); ++i)
	{
		const TCHAR Ch = UICanvasLogicInternal::FoldDiacritic(RawName[i]);
		if (FChar::IsAlnum(Ch) && Ch < 128)
		{
			Out.AppendChar(bCapNext ? FChar::ToUpper(Ch) : Ch);
			bCapNext = false;
		}
		else
		{
			bCapNext = true;
		}
	}
	if (Out.IsEmpty())
	{
		return Fallback;
	}
	if (FChar::IsDigit(Out[0]))
	{
		Out = TEXT("E") + Out;
	}
	return Out;
}

FString FUICanvasLogic::SanitizeCamelIdentifier(const FString& RawName, const FString& Fallback)
{
	FString Pascal = SanitizePascalIdentifier(RawName, Fallback);
	if (!Pascal.IsEmpty())
	{
		Pascal[0] = FChar::ToLower(Pascal[0]);
	}
	return Pascal;
}

FName FUICanvasLogic::MakeUniqueWidgetName(const FString& PreferredName, TSet<FName>& UsedNames)
{
	const FString Base = SanitizePascalIdentifier(PreferredName, TEXT("Widget"));
	FName Candidate(*Base);
	int32 Suffix = 2;
	while (UsedNames.Contains(Candidate))
	{
		Candidate = FName(*FString::Printf(TEXT("%s_%d"), *Base, Suffix++));
	}
	UsedNames.Add(Candidate);
	return Candidate;
}

TArray<FUICanvasActionCommand> FUICanvasLogic::ParseOnClickScript(const FString& Script, const FString& SelfElementName)
{
	TArray<FUICanvasActionCommand> Commands;
	if (Script.TrimStartAndEnd().IsEmpty())
	{
		return Commands;
	}

	const TArray<FString> Statements = UICanvasLogicInternal::SplitStatements(Script);
	for (const FString& Stmt : Statements)
	{
		int32 OpenParen = INDEX_NONE;
		int32 CloseParen = INDEX_NONE;
		if (!Stmt.FindChar(TEXT('('), OpenParen) || !Stmt.FindLastChar(TEXT(')'), CloseParen) || CloseParen <= OpenParen)
		{
			continue;
		}

		const FString Verb = Stmt.Left(OpenParen).TrimStartAndEnd().ToLower();
		const FString RawArgs = Stmt.Mid(OpenParen + 1, CloseParen - OpenParen - 1);
		const TArray<FString> Args = UICanvasLogicInternal::SplitArgs(RawArgs);

		FUICanvasActionCommand Cmd;
		if ((Verb == TEXT("texto") || Verb == TEXT("text")) && Args.Num() >= 2)
		{
			Cmd.Op = EUICanvasActionOp::SetText;
			Cmd.Target = UICanvasLogicInternal::EvaluateStringExpr(Args[0], SelfElementName);
			Cmd.Value = UICanvasLogicInternal::EvaluateStringExpr(Args[1], SelfElementName);
		}
		else if (Verb == TEXT("color") && Args.Num() >= 2)
		{
			Cmd.Op = EUICanvasActionOp::SetColor;
			Cmd.Target = UICanvasLogicInternal::EvaluateStringExpr(Args[0], SelfElementName);
			Cmd.Value = UICanvasLogicInternal::EvaluateStringExpr(Args[1], SelfElementName);
		}
		else if ((Verb == TEXT("mensaje") || Verb == TEXT("message")) && Args.Num() >= 1)
		{
			Cmd.Op = EUICanvasActionOp::Message;
			Cmd.Target = UICanvasLogicInternal::EvaluateStringExpr(Args[0], SelfElementName);
		}
		else if ((Verb == TEXT("ocultar") || Verb == TEXT("hide")) && Args.Num() >= 1)
		{
			Cmd.Op = EUICanvasActionOp::Hide;
			Cmd.Target = UICanvasLogicInternal::EvaluateStringExpr(Args[0], SelfElementName);
		}
		else if ((Verb == TEXT("mostrar") || Verb == TEXT("show")) && Args.Num() >= 1)
		{
			Cmd.Op = EUICanvasActionOp::Show;
			Cmd.Target = UICanvasLogicInternal::EvaluateStringExpr(Args[0], SelfElementName);
		}
		else if ((Verb == TEXT("alternar") || Verb == TEXT("toggle")) && Args.Num() >= 1)
		{
			Cmd.Op = EUICanvasActionOp::ToggleVisibility;
			Cmd.Target = UICanvasLogicInternal::EvaluateStringExpr(Args[0], SelfElementName);
		}

		if (Cmd.Op != EUICanvasActionOp::None)
		{
			Commands.Add(MoveTemp(Cmd));
		}
	}

	return Commands;
}

float FUICanvasLogic::RoundedRectDistance(float Px, float Py, float HalfW, float HalfH, float Radius)
{
	const float Qx = FMath::Abs(Px) - (HalfW - Radius);
	const float Qy = FMath::Abs(Py) - (HalfH - Radius);
	const float Ox = FMath::Max(Qx, 0.0f);
	const float Oy = FMath::Max(Qy, 0.0f);
	return FMath::Sqrt(Ox * Ox + Oy * Oy) + FMath::Min(FMath::Max(Qx, Qy), 0.0f) - Radius;
}

void FUICanvasLogic::GenerateRoundedRectPixels(float Radius, float Stroke, int32& OutSize, TArray<FColor>& OutPixels)
{
	const int32 R = FMath::Clamp(FMath::CeilToInt(Radius), 1, 512);
	const int32 S = FMath::Clamp(FMath::CeilToInt(Stroke), 0, 256);
	const int32 B = FMath::Max(R, S) + 2;
	OutSize = 2 * B + 2;
	const float Half = static_cast<float>(OutSize) * 0.5f;

	OutPixels.SetNumUninitialized(OutSize * OutSize);
	for (int32 Y = 0; Y < OutSize; ++Y)
	{
		for (int32 X = 0; X < OutSize; ++X)
		{
			const float D = RoundedRectDistance(static_cast<float>(X) + 0.5f - Half, static_cast<float>(Y) + 0.5f - Half, Half, Half, static_cast<float>(R));
			float Alpha = FMath::Clamp(0.5f - D, 0.0f, 1.0f);
			if (S > 0)
			{
				Alpha -= FMath::Clamp(0.5f - (D + static_cast<float>(S)), 0.0f, 1.0f);
			}
			const uint8 AByte = static_cast<uint8>(FMath::RoundToInt(FMath::Clamp(Alpha, 0.0f, 1.0f) * 255.0f));
			OutPixels[Y * OutSize + X] = FColor(255, 255, 255, AByte);
		}
	}
}

void FUICanvasLogic::GenerateEllipsePixels(int32 RingPixels, int32& OutSize, TArray<FColor>& OutPixels)
{
	OutSize = 256;
	const int32 Ring = FMath::Clamp(RingPixels, 0, 128);
	const float Half = static_cast<float>(OutSize) * 0.5f;

	OutPixels.SetNumUninitialized(OutSize * OutSize);
	for (int32 Y = 0; Y < OutSize; ++Y)
	{
		for (int32 X = 0; X < OutSize; ++X)
		{
			const float Dx = static_cast<float>(X) + 0.5f - Half;
			const float Dy = static_cast<float>(Y) + 0.5f - Half;
			const float D = FMath::Sqrt(Dx * Dx + Dy * Dy) - Half;
			float Alpha = FMath::Clamp(0.5f - D, 0.0f, 1.0f);
			if (Ring > 0)
			{
				Alpha -= FMath::Clamp(0.5f - (D + static_cast<float>(Ring)), 0.0f, 1.0f);
			}
			const uint8 AByte = static_cast<uint8>(FMath::RoundToInt(FMath::Clamp(Alpha, 0.0f, 1.0f) * 255.0f));
			OutPixels[Y * OutSize + X] = FColor(255, 255, 255, AByte);
		}
	}
}

void FUICanvasLogic::GenerateGradientPixels(const FLinearColor& ColorA, const FLinearColor& ColorB, int32& OutSize, TArray<FColor>& OutPixels)
{
	OutSize = 64;
	OutPixels.SetNumUninitialized(OutSize * OutSize);
	const float Denom = static_cast<float>(OutSize - 1);
	// Unreal texture rows run top-to-bottom (Y=0 is top), matching diagonal top-left -> bottom-right.
	for (int32 Y = 0; Y < OutSize; ++Y)
	{
		const float VDown = static_cast<float>(Y) / Denom;
		for (int32 X = 0; X < OutSize; ++X)
		{
			const float U = static_cast<float>(X) / Denom;
			const float T = FMath::Clamp(((U * 2.0f - 1.0f) + (VDown * 2.0f - 1.0f)) * 0.25f + 0.5f, 0.0f, 1.0f);
			const FLinearColor Blended = FMath::Lerp(ColorA, ColorB, T);
			OutPixels[Y * OutSize + X] = Blended.ToFColor(true);
		}
	}
}

FString FUICanvasLogic::GenerateViewBaseHeaderCode(const FUICanvasDesignData& Design)
{
	const FString BaseClass = SanitizePascalIdentifier(Design.Canvas.ClassName, TEXT("CanvasScreen")) + TEXT("ViewBase");
	FString Out;
	Out += FString::Printf(TEXT("// Generated by UI Canvas for \"%s\". Overwritten on re-export: put custom logic in %sView.h/.cpp.\n"),
		*Design.Canvas.Name, *SanitizePascalIdentifier(Design.Canvas.ClassName, TEXT("CanvasScreen")));
	Out += TEXT("#pragma once\n\n");
	Out += TEXT("#include \"CoreMinimal.h\"\n");
	Out += TEXT("#include \"UICanvasWidget.h\"\n");
	Out += FString::Printf(TEXT("#include \"%s.generated.h\"\n\n"), *BaseClass);
	Out += TEXT("UCLASS(Abstract)\n");
	Out += FString::Printf(TEXT("class U%s : public UUICanvasWidget\n"), *BaseClass);
	Out += TEXT("{\n");
	Out += TEXT("\tGENERATED_BODY()\n\n");
	Out += TEXT("protected:\n");
	Out += TEXT("\tvirtual void NativeConstruct() override;\n\n");

	TSet<FString> UsedMethods;
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		const FString Pascal = SanitizePascalIdentifier(El.Name, TEXT("Element"));
		if (El.Type == EUICanvasElementType::Button)
		{
			FString Method = FString::Printf(TEXT("On%sClicked"), *Pascal);
			if (!UsedMethods.Contains(Method))
			{
				UsedMethods.Add(Method);
				Out += FString::Printf(TEXT("\tvirtual void %s();\n"), *Method);
			}
		}
		else if (El.Type == EUICanvasElementType::Slider)
		{
			FString Method = FString::Printf(TEXT("On%sChanged"), *Pascal);
			if (!UsedMethods.Contains(Method))
			{
				UsedMethods.Add(Method);
				Out += FString::Printf(TEXT("\tvirtual void %s(float Value);\n"), *Method);
			}
		}
		else if (El.Type == EUICanvasElementType::Toggle)
		{
			FString Method = FString::Printf(TEXT("On%sChanged"), *Pascal);
			if (!UsedMethods.Contains(Method))
			{
				UsedMethods.Add(Method);
				Out += FString::Printf(TEXT("\tvirtual void %s(bool bIsChecked);\n"), *Method);
			}
		}
		else if (El.Type == EUICanvasElementType::Dropdown)
		{
			FString Method = FString::Printf(TEXT("On%sChanged"), *Pascal);
			if (!UsedMethods.Contains(Method))
			{
				UsedMethods.Add(Method);
				Out += FString::Printf(TEXT("\tvirtual void %s(const FString& Option, int32 Index);\n"), *Method);
			}
		}
		else if (El.Type == EUICanvasElementType::InputField)
		{
			FString Method = FString::Printf(TEXT("On%sCommitted"), *Pascal);
			if (!UsedMethods.Contains(Method))
			{
				UsedMethods.Add(Method);
				Out += FString::Printf(TEXT("\tvirtual void %s(const FText& Text);\n"), *Method);
			}
		}
	}

	Out += TEXT("\nprivate:\n");
	Out += TEXT("\tUFUNCTION()\n\tvoid DispatchElementClicked(const FString& ElementName);\n");
	Out += TEXT("\tUFUNCTION()\n\tvoid DispatchSliderChanged(const FString& ElementName, float Value);\n");
	Out += TEXT("\tUFUNCTION()\n\tvoid DispatchToggleChanged(const FString& ElementName, bool bIsChecked);\n");
	Out += TEXT("\tUFUNCTION()\n\tvoid DispatchDropdownChanged(const FString& ElementName, const FString& Option, int32 Index);\n");
	Out += TEXT("\tUFUNCTION()\n\tvoid DispatchInputCommitted(const FString& ElementName, const FText& Text);\n");
	Out += TEXT("};\n");
	return Out;
}

FString FUICanvasLogic::GenerateViewBaseSourceCode(const FUICanvasDesignData& Design)
{
	const FString BaseClass = SanitizePascalIdentifier(Design.Canvas.ClassName, TEXT("CanvasScreen")) + TEXT("ViewBase");
	FString Out;
	Out += FString::Printf(TEXT("#include \"%s.h\"\n\n"), *BaseClass);
	Out += FString::Printf(TEXT("void U%s::NativeConstruct()\n"), *BaseClass);
	Out += TEXT("{\n");
	Out += TEXT("\tSuper::NativeConstruct();\n");
	Out += FString::Printf(TEXT("\tOnElementClicked.AddUniqueDynamic(this, &U%s::DispatchElementClicked);\n"), *BaseClass);
	Out += FString::Printf(TEXT("\tOnSliderValueChanged.AddUniqueDynamic(this, &U%s::DispatchSliderChanged);\n"), *BaseClass);
	Out += FString::Printf(TEXT("\tOnToggleChanged.AddUniqueDynamic(this, &U%s::DispatchToggleChanged);\n"), *BaseClass);
	Out += FString::Printf(TEXT("\tOnDropdownChanged.AddUniqueDynamic(this, &U%s::DispatchDropdownChanged);\n"), *BaseClass);
	Out += FString::Printf(TEXT("\tOnInputCommitted.AddUniqueDynamic(this, &U%s::DispatchInputCommitted);\n"), *BaseClass);
	Out += TEXT("}\n\n");

	// Dispatchers
	Out += FString::Printf(TEXT("void U%s::DispatchElementClicked(const FString& ElementName)\n{\n"), *BaseClass);
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		if (El.Type == EUICanvasElementType::Button)
		{
			const FString Pascal = SanitizePascalIdentifier(El.Name, TEXT("Element"));
			Out += FString::Printf(TEXT("\tif (ElementName == TEXT(\"%s\")) { On%sClicked(); return; }\n"), *El.Name.Replace(TEXT("\""), TEXT("'")), *Pascal);
		}
	}
	Out += TEXT("}\n\n");

	Out += FString::Printf(TEXT("void U%s::DispatchSliderChanged(const FString& ElementName, float Value)\n{\n"), *BaseClass);
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		if (El.Type == EUICanvasElementType::Slider)
		{
			const FString Pascal = SanitizePascalIdentifier(El.Name, TEXT("Element"));
			Out += FString::Printf(TEXT("\tif (ElementName == TEXT(\"%s\")) { On%sChanged(Value); return; }\n"), *El.Name.Replace(TEXT("\""), TEXT("'")), *Pascal);
		}
	}
	Out += TEXT("}\n\n");

	Out += FString::Printf(TEXT("void U%s::DispatchToggleChanged(const FString& ElementName, bool bIsChecked)\n{\n"), *BaseClass);
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		if (El.Type == EUICanvasElementType::Toggle)
		{
			const FString Pascal = SanitizePascalIdentifier(El.Name, TEXT("Element"));
			Out += FString::Printf(TEXT("\tif (ElementName == TEXT(\"%s\")) { On%sChanged(bIsChecked); return; }\n"), *El.Name.Replace(TEXT("\""), TEXT("'")), *Pascal);
		}
	}
	Out += TEXT("}\n\n");

	Out += FString::Printf(TEXT("void U%s::DispatchDropdownChanged(const FString& ElementName, const FString& Option, int32 Index)\n{\n"), *BaseClass);
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		if (El.Type == EUICanvasElementType::Dropdown)
		{
			const FString Pascal = SanitizePascalIdentifier(El.Name, TEXT("Element"));
			Out += FString::Printf(TEXT("\tif (ElementName == TEXT(\"%s\")) { On%sChanged(Option, Index); return; }\n"), *El.Name.Replace(TEXT("\""), TEXT("'")), *Pascal);
		}
	}
	Out += TEXT("}\n\n");

	Out += FString::Printf(TEXT("void U%s::DispatchInputCommitted(const FString& ElementName, const FText& Text)\n{\n"), *BaseClass);
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		if (El.Type == EUICanvasElementType::InputField)
		{
			const FString Pascal = SanitizePascalIdentifier(El.Name, TEXT("Element"));
			Out += FString::Printf(TEXT("\tif (ElementName == TEXT(\"%s\")) { On%sCommitted(Text); return; }\n"), *El.Name.Replace(TEXT("\""), TEXT("'")), *Pascal);
		}
	}
	Out += TEXT("}\n\n");

	// Default virtual bodies
	TSet<FString> Emitted;
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		const FString Pascal = SanitizePascalIdentifier(El.Name, TEXT("Element"));
		if (El.Type == EUICanvasElementType::Button)
		{
			const FString Method = FString::Printf(TEXT("On%sClicked"), *Pascal);
			if (!Emitted.Contains(Method))
			{
				Emitted.Add(Method);
				Out += FString::Printf(TEXT("void U%s::%s()\n{\n"), *BaseClass, *Method);
				if (!El.OnClickScript.IsEmpty())
				{
					Out += TEXT("\t// Embedded onClick script from design:\n");
					TArray<FString> Lines;
					El.OnClickScript.ParseIntoArrayLines(Lines);
					for (const FString& Line : Lines)
					{
						Out += FString::Printf(TEXT("\t// %s\n"), *Line);
					}
				}
				Out += TEXT("}\n\n");
			}
		}
		else if (El.Type == EUICanvasElementType::Slider)
		{
			const FString Method = FString::Printf(TEXT("On%sChanged"), *Pascal);
			if (!Emitted.Contains(Method))
			{
				Emitted.Add(Method);
				Out += FString::Printf(TEXT("void U%s::%s(float Value) {}\n\n"), *BaseClass, *Method);
			}
		}
		else if (El.Type == EUICanvasElementType::Toggle)
		{
			const FString Method = FString::Printf(TEXT("On%sChanged"), *Pascal);
			if (!Emitted.Contains(Method))
			{
				Emitted.Add(Method);
				Out += FString::Printf(TEXT("void U%s::%s(bool bIsChecked) {}\n\n"), *BaseClass, *Method);
			}
		}
		else if (El.Type == EUICanvasElementType::Dropdown)
		{
			const FString Method = FString::Printf(TEXT("On%sChanged"), *Pascal);
			if (!Emitted.Contains(Method))
			{
				Emitted.Add(Method);
				Out += FString::Printf(TEXT("void U%s::%s(const FString& Option, int32 Index) {}\n\n"), *BaseClass, *Method);
			}
		}
		else if (El.Type == EUICanvasElementType::InputField)
		{
			const FString Method = FString::Printf(TEXT("On%sCommitted"), *Pascal);
			if (!Emitted.Contains(Method))
			{
				Emitted.Add(Method);
				Out += FString::Printf(TEXT("void U%s::%s(const FText& Text) {}\n\n"), *BaseClass, *Method);
			}
		}
	}

	return Out;
}

FString FUICanvasLogic::GenerateViewSubclassHeaderCode(const FUICanvasDesignData& Design)
{
	const FString Stem = SanitizePascalIdentifier(Design.Canvas.ClassName, TEXT("CanvasScreen"));
	const FString BaseClass = Stem + TEXT("ViewBase");
	const FString ViewClass = Stem + TEXT("View");

	FString FirstButtonMethod;
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		if (El.Type == EUICanvasElementType::Button)
		{
			FirstButtonMethod = FString::Printf(TEXT("On%sClicked"), *SanitizePascalIdentifier(El.Name, TEXT("Element")));
			break;
		}
	}

	FString Out;
	Out += FString::Printf(TEXT("// Custom logic for \"%s\". Created once and never overwritten by UI Canvas.\n"), *Design.Canvas.Name);
	Out += TEXT("#pragma once\n\n");
	Out += FString::Printf(TEXT("#include \"%s.h\"\n"), *BaseClass);
	Out += FString::Printf(TEXT("#include \"%s.generated.h\"\n\n"), *ViewClass);
	Out += TEXT("UCLASS()\n");
	Out += FString::Printf(TEXT("class U%s : public U%s\n"), *ViewClass, *BaseClass);
	Out += TEXT("{\n");
	Out += TEXT("\tGENERATED_BODY()\n\n");
	if (!FirstButtonMethod.IsEmpty())
	{
		Out += TEXT("protected:\n");
		Out += FString::Printf(TEXT("\tvirtual void %s() override;\n"), *FirstButtonMethod);
	}
	Out += TEXT("};\n");
	return Out;
}

FString FUICanvasLogic::GenerateViewSubclassSourceCode(const FUICanvasDesignData& Design)
{
	const FString Stem = SanitizePascalIdentifier(Design.Canvas.ClassName, TEXT("CanvasScreen"));
	const FString ViewClass = Stem + TEXT("View");

	FString FirstButtonName;
	FString FirstButtonMethod;
	for (const FUICanvasElementSpec& El : Design.Elements)
	{
		if (El.Type == EUICanvasElementType::Button)
		{
			FirstButtonName = El.Name;
			FirstButtonMethod = FString::Printf(TEXT("On%sClicked"), *SanitizePascalIdentifier(El.Name, TEXT("Element")));
			break;
		}
	}

	FString Out;
	Out += FString::Printf(TEXT("#include \"%s.h\"\n"), *ViewClass);
	Out += TEXT("#include \"UICanvasLog.h\"\n\n");
	if (!FirstButtonMethod.IsEmpty())
	{
		Out += FString::Printf(TEXT("void U%s::%s()\n"), *ViewClass, *FirstButtonMethod);
		Out += TEXT("{\n");
		Out += FString::Printf(TEXT("\tUE_LOG(LogUICanvas, Log, TEXT(\"Clicked %s\"));\n"), *FirstButtonName.Replace(TEXT("\""), TEXT("'")));
		Out += TEXT("}\n");
	}
	return Out;
}
