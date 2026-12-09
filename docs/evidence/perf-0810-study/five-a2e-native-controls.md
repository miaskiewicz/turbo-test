# Ordinary-executable native controls — a2e graph

These full-workload captures use the unchanged ordinary a2e executable, with external native
sampling and no Inspector. All five warmups and captures match the standard per-file test
results. They are structural controls, not final-release A/B measurements. The [JSON receipt](five-a2e-native-controls.json)
records exact binary, SDK and source provenance; the ordinary binary was built from the
recorded 6cf250e base plus its preserved source patch, equivalent in runtime to release 8d1131a.
Host load and sampling effects remain. Old graphs are not relabeled as the final release.

Compare these with the [Inspector-enabled profiles](five-a2e-diagnostic.md). Native bucket
shares use non-wait leaf weights and retain unclassified symbols. All-thread wait weights
include helper threads. Shares are heuristic attribution, not measured CPU fractions.

| Workload | Native chunks | Non-wait weights | Unclassified | Parse/compile | Properties/IC | GC | Native DOM |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| payroll-app | 6 | 175,256 | 42.94% | 13.85% | 10.88% | 6.25% | 6.91% |
| ui-design-components | 3 | 79,969 | 40.84% | 11.13% | 13.11% | 8.37% | 7.78% |
| website-global | 1 | 10,763 | 45.52% | 10.19% | 11.70% | 5.97% | 8.89% |
| standalone-chat-app | 1 | 3,671 | 40.97% | 14.76% | 12.67% | 5.01% | 6.54% |
| flux-apis | 8 | 208,775 | 55.26% | 8.22% | 8.42% | 14.25% | 0.02% |

## Native symbols and resource context

### payroll-app

Diagnostic capture wall 100.54s; external user+system CPU 310.74s;
max RSS 2,061,369,344 bytes. These values are not paired timings.

| Leading non-wait leaf symbol | Sample weights |
| --- | ---: |
| `__open  (in libsystem_kernel.dylib)` | 4461 |
| `v8::internal::Deserializer<v8::internal::Isolate>::ReadSingleBytecodeData<v8::internal::SlotAccessorForHeapObject>(unsigned char, v8::internal::SlotAccessorForHeapObject)  (in release-0.8.10-doma2e-final)` | 4007 |
| `v8::internal::LookupIterator::LookupInRegularHolder<false>(v8::internal::Tagged<v8::internal::Map>, v8::internal::Tagged<v8::internal::JSReceiver>)  (in release-0.8.10-doma2e-final)` | 3127 |
| `_xzm_xzone_malloc_tiny  (in libsystem_malloc.dylib)` | 2935 |
| `_xzm_free_main  (in libsystem_malloc.dylib)` | 2897 |
| `_RNvNtNtCse2U7eOKycIR_21turbo_dom_browser_env11browser_env13dom_ownership13reconcile_all  (in release-0.8.10-doma2e-final)` | 2573 |
| `Builtins_LoadICGenericBaseline  (in release-0.8.10-doma2e-final)` | 2497 |
| `_platform_memset  (in libsystem_platform.dylib)` | 2303 |

### ui-design-components

Diagnostic capture wall 52.18s; external user+system CPU 148.78s;
max RSS 1,340,407,808 bytes. These values are not paired timings.

| Leading non-wait leaf symbol | Sample weights |
| --- | ---: |
| `_RNvNtNtCse2U7eOKycIR_21turbo_dom_browser_env11browser_env13dom_ownership13reconcile_all  (in release-0.8.10-doma2e-final)` | 1894 |
| `v8::internal::LookupIterator::LookupInRegularHolder<false>(v8::internal::Tagged<v8::internal::Map>, v8::internal::Tagged<v8::internal::JSReceiver>)  (in release-0.8.10-doma2e-final)` | 1665 |
| `__open  (in libsystem_kernel.dylib)` | 1624 |
| `v8::internal::MarkCompactCollector::ProcessMarkingWorklist<(v8::internal::MarkCompactCollector::MarkingWorklistProcessingMode)0>(v8::base::TimeDelta, unsigned long)  (in release-0.8.10-doma2e-final)` | 1586 |
| `Builtins_LoadICGenericBaseline  (in release-0.8.10-doma2e-final)` | 1430 |
| `Builtins_KeyedLoadIC_Megamorphic  (in release-0.8.10-doma2e-final)` | 1284 |
| `_xzm_free_main  (in libsystem_malloc.dylib)` | 1267 |
| `_xzm_xzone_malloc_tiny  (in libsystem_malloc.dylib)` | 1246 |

### website-global

Diagnostic capture wall 6.78s; external user+system CPU 16.72s;
max RSS 824,328,192 bytes. These values are not paired timings.

| Leading non-wait leaf symbol | Sample weights |
| --- | ---: |
| `_RINvNvXs16_NtCsbAueruWu745_2v87supportFUKCpEpINtB9_7CFnFrompE7mapping4c_fnNCNvXsd_NtBb_8functionFUKCPNtB1i_20FunctionCallbackInfoEuINtB9_9MapFnFromNvNtCse2U7eOKycIR_21turbo_dom_browser_env11browser_env24make_native_dom_functionE7mapping0uB1A_EB2p_  (in release-0.8.10-doma2e-final)` | 317 |
| `__open  (in libsystem_kernel.dylib)` | 294 |
| `v8::internal::DescriptorArray::SortImpl(int)  (in release-0.8.10-doma2e-final)` | 210 |
| `v8::internal::LookupIterator::LookupInRegularHolder<false>(v8::internal::Tagged<v8::internal::Map>, v8::internal::Tagged<v8::internal::JSReceiver>)  (in release-0.8.10-doma2e-final)` | 203 |
| `_xzm_xzone_malloc_tiny  (in libsystem_malloc.dylib)` | 191 |
| `_RNvNtNtCse2U7eOKycIR_21turbo_dom_browser_env11browser_env13dom_ownership13reconcile_all  (in release-0.8.10-doma2e-final)` | 190 |
| `_xzm_free_main  (in libsystem_malloc.dylib)` | 179 |
| `v8::internal::Deserializer<v8::internal::Isolate>::ReadSingleBytecodeData<v8::internal::SlotAccessorForHeapObject>(unsigned char, v8::internal::SlotAccessorForHeapObject)  (in release-0.8.10-doma2e-final)` | 175 |

### standalone-chat-app

Diagnostic capture wall 3.27s; external user+system CPU 7.34s;
max RSS 683,065,344 bytes. These values are not paired timings.

| Leading non-wait leaf symbol | Sample weights |
| --- | ---: |
| `__open  (in libsystem_kernel.dylib)` | 185 |
| `v8::internal::Deserializer<v8::internal::Isolate>::ReadSingleBytecodeData<v8::internal::SlotAccessorForHeapObject>(unsigned char, v8::internal::SlotAccessorForHeapObject)  (in release-0.8.10-doma2e-final)` | 130 |
| `_xzm_xzone_malloc_tiny  (in libsystem_malloc.dylib)` | 100 |
| `v8::internal::Deserializer<v8::internal::Isolate>::ReadVariableRawData<v8::internal::SlotAccessorForHeapObject>(unsigned char, v8::internal::SlotAccessorForHeapObject)  (in release-0.8.10-doma2e-final)` | 83 |
| `_RNvNtNtCse2U7eOKycIR_21turbo_dom_browser_env11browser_env13dom_ownership13reconcile_all  (in release-0.8.10-doma2e-final)` | 79 |
| `v8::internal::LookupIterator::LookupInRegularHolder<false>(v8::internal::Tagged<v8::internal::Map>, v8::internal::Tagged<v8::internal::JSReceiver>)  (in release-0.8.10-doma2e-final)` | 78 |
| `_xzm_free_main  (in libsystem_malloc.dylib)` | 74 |
| `Builtins_LoadICGenericBaseline  (in release-0.8.10-doma2e-final)` | 69 |

### flux-apis

Diagnostic capture wall 139.31s; external user+system CPU 360.15s;
max RSS 3,971,661,824 bytes. These values are not paired timings.

| Leading non-wait leaf symbol | Sample weights |
| --- | ---: |
| `__open  (in libsystem_kernel.dylib)` | 16469 |
| `v8::internal::MarkCompactCollector::ProcessMarkingWorklist<(v8::internal::MarkCompactCollector::MarkingWorklistProcessingMode)0>(v8::base::TimeDelta, unsigned long)  (in release-0.8.10-doma2e-final)` | 5177 |
| `read  (in libsystem_kernel.dylib)` | 4362 |
| `v8::internal::Scavenger::ScavengeObject<v8::internal::FullHeapObjectSlot>(v8::internal::FullHeapObjectSlot, v8::internal::Tagged<v8::internal::HeapObject>)  (in release-0.8.10-doma2e-final)` | 4353 |
| `v8::internal::HeapObject::SizeFromMap(v8::internal::Tagged<v8::internal::Map>) const  (in release-0.8.10-doma2e-final)` | 3910 |
| `v8::internal::MarkingVisitorBase<v8::internal::MainMarkingVisitor>::ProcessStrongHeapObject<v8::internal::FullHeapObjectSlot>(v8::internal::Tagged<v8::internal::HeapObject>, v8::internal::FullHeapObjectSlot, v8::internal::Tagged<v8::internal::HeapObject>)  (in release-0.8.10-doma2e-final)` | 3872 |
| `v8::internal::Deserializer<v8::internal::Isolate>::ReadSingleBytecodeData<v8::internal::SlotAccessorForHeapObject>(unsigned char, v8::internal::SlotAccessorForHeapObject)  (in release-0.8.10-doma2e-final)` | 3375 |
| `__getattrlist  (in libsystem_kernel.dylib)` | 3050 |

## Interpretation limits

A profiling symbol visible only with Inspector is not a production optimization target.
Map repeated ordinary leaf/parent stacks to exact runner code before writing a proposal.
Absolute sample counts differ with run duration and sampling gaps; they are not paired effect
sizes. None of these captures establish a release speed difference. Child Node JavaScript is
outside the runner Inspector and child native stacks are outside the main-runner samples.
Use retained process-tree resource data for child attribution; native attach misses startup.
RSS sums can double-count shared pages. Retain all unknown symbols and raw data.
The filesystem heuristic misses some suffixless Darwin names such as `__open`; these remain
visible as unclassified samples and in the symbol tables. A small filesystem bucket does
not prove negligible filesystem cost.

The next speed check remains the separate final-source cold/warm balanced A/B protocol.
Five experimental branches need unchanged correctness and their own complete comparisons.
