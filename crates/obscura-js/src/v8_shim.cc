#include "v8-template.h"
#include "v8-function-callback.h"
#include "support.h"

namespace {
void HtmlAllCollectionCall(
    const v8::FunctionCallbackInfo<v8::Value>& info) {
  info.GetReturnValue().SetNull();
}
}  // namespace

extern "C" void obscura_v8_mark_object_template_undetectable(
    const v8::ObjectTemplate* object_template) {
  if (object_template != nullptr) {
    auto templ = support::ptr_to_local(object_template);
    templ->MarkAsUndetectable();
    templ->SetCallAsFunctionHandler(HtmlAllCollectionCall);
  }
}
