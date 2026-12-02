#pragma once

#include "CoreMinimal.h"
#include "Engine/DeveloperSettings.h"
#include "UICanvasSettings.generated.h"

/** Project Settings > Plugins > UI Canvas (saved in Config/DefaultEditor.ini, shared with the team). */
UCLASS(config = Editor, defaultconfig, meta = (DisplayName = "UI Canvas"))
class UUICanvasSettings : public UDeveloperSettings
{
	GENERATED_BODY()

public:
	/**
	 * Import every design that Lienzo UI exports to <Project>/LienzoUI/Designs/*.json: on editor startup and whenever
	 * a design, picture or font there changes. Creates or updates WBP_<Class> and DA_<Class> in /Game/UICanvas.
	 */
	UPROPERTY(config, EditAnywhere, Category = "Lienzo UI", meta = (DisplayName = "Auto-import Lienzo UI designs"))
	bool bAutoImportLienzoDesigns = true;

	virtual FName GetContainerName() const override { return FName(TEXT("Project")); }
	virtual FName GetCategoryName() const override { return FName(TEXT("Plugins")); }
	virtual FName GetSectionName() const override { return FName(TEXT("UICanvas")); }

#if WITH_EDITOR
	virtual FText GetSectionText() const override { return NSLOCTEXT("UICanvasSettings", "Section", "UI Canvas"); }
	virtual FText GetSectionDescription() const override
	{
		return NSLOCTEXT("UICanvasSettings", "SectionDescription", "UI Canvas importer options, including the Lienzo UI auto-import.");
	}
#endif
};
