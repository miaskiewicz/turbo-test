#include <node.h>
// Exercise Node's actual registration-version check, not a simulated error.
#undef NODE_MODULE_VERSION
#define NODE_MODULE_VERSION 1
namespace bad_abi {
void Initialize(v8::Local<v8::Object> exports) {}
NODE_MODULE(legacy_bad_abi, Initialize)
}
