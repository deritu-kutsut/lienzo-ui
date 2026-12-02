#pragma once

#include "CoreMinimal.h"
#include "Tutorial/UICanvasTutorial.h"

namespace UICanvasTutorialSteps
{
	/** Builds the Beginner, Intermediate, and Pro tutorial tracks for UI Canvas. */
	TArray<FUICanvasTutorialStep> Build(EUICanvasTutorialLevel Level);
}
