#include <nan.h>
namespace fixture {
class Worker : public Nan::AsyncWorker {
 public:
  Worker(Nan::Callback* cb, double value, bool fail)
      : Nan::AsyncWorker(cb), value_(value), fail_(fail) {}
  void Execute() override { if (fail_) SetErrorMessage("native async failure"); }
  void HandleOKCallback() override {
    v8::Local<v8::Value> args[] = {Nan::Null(), Nan::New(value_)};
    callback->Call(2, args, async_resource);
  }
 private:
  double value_;
  bool fail_;
};
NAN_METHOD(AsyncValue) {
  if (info.Length() != 2 || !info[0]->IsNumber() || !info[1]->IsFunction())
    return Nan::ThrowTypeError("asyncValue(number, callback)");
  Nan::AsyncQueueWorker(new Worker(new Nan::Callback(info[1].As<v8::Function>()), Nan::To<double>(info[0]).FromJust(), false));
}
NAN_METHOD(AsyncError) {
  if (info.Length() != 1 || !info[0]->IsFunction())
    return Nan::ThrowTypeError("asyncError(callback)");
  Nan::AsyncQueueWorker(new Worker(new Nan::Callback(info[0].As<v8::Function>()), 0, true));
}
NAN_METHOD(CallCallback) {
  if (info.Length() < 2 || !info[0]->IsFunction())
    return Nan::ThrowTypeError("callCallback(callback, value[, receiver])");
  v8::Local<v8::Object> receiver = info.This();
  if (info.Length() > 2 && info[2]->IsObject()) receiver = info[2].As<v8::Object>();
  v8::Local<v8::Value> args[] = {info[1]};
  auto result = Nan::Call(info[0].As<v8::Function>(), receiver, 1, args);
  if (!result.IsEmpty()) info.GetReturnValue().Set(result.ToLocalChecked());
}
NAN_METHOD(Echo) { if (info.Length()) info.GetReturnValue().Set(info[0]); }
NAN_METHOD(Receiver) { info.GetReturnValue().Set(info.This()); }
NAN_METHOD(CreateObject) {
  auto value = Nan::New<v8::Object>();
  Nan::Set(value, Nan::New("value").ToLocalChecked(), Nan::New(7));
  Nan::SetMethod(value, "echo", Echo);
  Nan::SetMethod(value, "receiver", Receiver);
  Nan::Set(value, Nan::New("self").ToLocalChecked(), value);
  Nan::DefineOwnProperty(value, Nan::New("hidden").ToLocalChecked(), Nan::New(9), v8::DontEnum);
  info.GetReturnValue().Set(value);
}
NAN_MODULE_INIT(Initialize) {
  Nan::SetMethod(target, "asyncValue", AsyncValue);
  Nan::SetMethod(target, "asyncError", AsyncError);
  Nan::SetMethod(target, "callCallback", CallCallback);
  Nan::SetMethod(target, "echo", Echo);
  Nan::SetMethod(target, "createObject", CreateObject);
}
NODE_MODULE(legacy_fixture, Initialize)
}
