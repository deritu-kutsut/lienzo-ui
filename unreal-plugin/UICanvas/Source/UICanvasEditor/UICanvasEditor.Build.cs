using UnrealBuildTool;

public class UICanvasEditor : ModuleRules
{
	public UICanvasEditor(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;

		PrivateDependencyModuleNames.AddRange(new string[]
		{
			"Core",
			"CoreUObject",
			"Engine",
			"Slate",
			"SlateCore",
			"InputCore",
			"ToolMenus",
			"UnrealEd",
			"MainFrame",
			"Projects",
			"UMG",
			"UMGEditor",
			"AssetRegistry",
			"AssetTools",
			"ContentBrowser",
			"DesktopPlatform",
			"ImageCore",
			"KismetCompiler",
			"BlueprintGraph",
			"UICanvas",
			"DirectoryWatcher",
			"DeveloperSettings"
		});
	}
}
