# Two independent experiments

Frozen control: TurboTest02038f8 runtime636059c, acceptedDOM9e34ed08. Fourworkers on18logical CPUs, CI1, fixed priorUI/payroll sources. No accepted/rejected prototype mixing or repin.

1. gc-start64: only background-JIT/no-explicit-heap-limit default semispace floor32→64MB, ceiling128 unchanged. Full-core/small-host/explicitheap defaults unchanged. Goal fewer GC events; possible memory increase measured.
2. tf-inline460: only background-JIT branch adds max-inlined-bytecode-size-cumulative460(default920). Small-function inlining/tier-up3000/GC/heap/compiler caps unchanged. Goal less expensive ordinary TurboFan code cloning.

Screen each independently: full candidate correctness warmup then exactly4ABBA vscontrol. Firstcontrolwarmup explicitly validates identical OS-time wrapper; control's existing cache is already warm. Preserve7526UI inventory. Prefer>=3%lower elapsed OR>=3%lower child CPU, both pairdirections favorable for winningmetric, othermetric no>2%regression. Heapcandidate also require mean reported native peakRSS no>25%increase; disclose memory cost. Reject otherwise; no automatic additionalblocks. Promisingcandidates require payroll acceptance before merge; do not combine two flags without validating combined behavior.

Every swapped CLI copy uses same OS /usr/bin/time -lp wrapper around actualnative executable, not aroundNode. Nativebinary remains uninstrumented; recordreportednative-command maximumRSS(bytes onthismacOS), wall andtotal child CPU. Wrapper overhead included equally inallvariants. Versionartifactdirectories unchanged; only temporary installedCLI patched andrestored afterphase. No arbitrarymemorysampling/profiling. All benchmarkexec requiresescalation becausemacOS time reads kern.clockrate. Process/hostload preflight and explicit DOM CPUhandoff beforetiming.

User-requested follow-up after GC64 screen: test48MB midpoint independently, same acceptance and fourABBA; no flag mixing. Inline460 payroll acceptance pending.
