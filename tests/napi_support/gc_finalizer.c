#include "napi.h"

static int calls;
static napi_status allocation = -1;

static void finalize(napi_env env, void *data, void *hint) {
    (void)data;
    (void)hint;
    napi_value value;
    allocation = napi_create_object(env, &value);
    if (allocation == napi_ok) {
        napi_value property;
        allocation = napi_create_int32(env, 42, &property);
        if (allocation == napi_ok) allocation = napi_set_named_property(env, value, "answer", property);
    }
    calls++;
}

static napi_value watch(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value value, result;
    napi_get_cb_info(env, info, &argc, &value, NULL, NULL);
    napi_status status = napi_add_finalizer(env, value, NULL, finalize, NULL, NULL);
    napi_create_int32(env, status, &result);
    return result;
}

static void throw_finalizer(napi_env env, void *data, void *hint) {
    (void)data;
    (void)hint;
    napi_throw_error(env, NULL, "late native finalizer sentinel");
}

static napi_value watch_throw(napi_env env, napi_callback_info info) {
    size_t argc = 1;
    napi_value value, result;
    napi_get_cb_info(env, info, &argc, &value, NULL, NULL);
    napi_status status = napi_add_finalizer(env, value, NULL, throw_finalizer, NULL, NULL);
    napi_create_int32(env, status, &result);
    return result;
}

int32_t node_api_module_get_api_version_v1(void) { return 10; }

static napi_value state(napi_env env, napi_callback_info info) {
    (void)info;
    napi_value result, count, status;
    napi_create_array_with_length(env, 2, &result);
    napi_create_int32(env, calls, &count);
    napi_create_int32(env, allocation, &status);
    napi_set_element(env, result, 0, count);
    napi_set_element(env, result, 1, status);
    return result;
}

napi_value napi_register_module_v1(napi_env env, napi_value exports) {
    napi_value callback;
    napi_create_function(env, "watch", NAPI_AUTO_LENGTH, watch, NULL, &callback);
    napi_set_named_property(env, exports, "watch", callback);
    napi_create_function(env, "watchThrow", NAPI_AUTO_LENGTH, watch_throw, NULL, &callback);
    napi_set_named_property(env, exports, "watchThrow", callback);
    napi_create_function(env, "state", NAPI_AUTO_LENGTH, state, NULL, &callback);
    napi_set_named_property(env, exports, "state", callback);
    return exports;
}
