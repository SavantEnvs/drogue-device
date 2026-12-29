// Disable LeakSanitizer at build time (ASan stays on); linked into every fuzz binary by build.sh.
extern "C" int __lsan_is_turned_off() { return 1; }
