// Викликається ще до запуску рушія.
extern "C" void popil_start(void);
__attribute__((constructor, used)) static void popil_boot(void) { popil_start(); }
