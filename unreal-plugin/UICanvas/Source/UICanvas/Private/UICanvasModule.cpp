#include "UICanvasLog.h"
#include "Modules/ModuleManager.h"

DEFINE_LOG_CATEGORY(LogUICanvas);

class FUICanvasModule : public IModuleInterface
{
public:
	virtual void StartupModule() override {}
	virtual void ShutdownModule() override {}
};

IMPLEMENT_MODULE(FUICanvasModule, UICanvas)
