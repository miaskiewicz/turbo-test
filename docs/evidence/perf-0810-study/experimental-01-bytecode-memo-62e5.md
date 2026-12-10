# Bytecode reuse first cut: rejected

This is the fourth cut in user-visible execution order, internally trial `01-bytecode-memo`.
The user explicitly rejected it during the warm block and requested Buffer copy next,
then an independent combined Jest mock-state + TS config comparison against stock 0.8.10.
No bytecode patch was merged. Its current native run drained normally before the unused
queue stopped; no process was killed and no retained sample was substituted.

A is unchanged stock 0.8.10 with DOM `62e5ae81`; B is the independent bounded immutable
bytecode-byte memo. Four workers, full Flux Node/Jest workload, same source/SDK, ordinary
optimized binaries and independent cache directories. See the [retained receipt](experimental-01-bytecode-memo-62e5.json).

Cold completed the full `ABBABAAB` block. Median wall was 2.73% slower and median CPU
1.46% higher. Mean wall favored B by 9.26%, strongly affected by the slow first stock run.
The first pair alone was 194.09 seconds stock versus 127.43 seconds trial; that preliminary
34% lead did not establish a steady application speed gain.

Warm stopped after seven passing measured runs (`ABBABAA`) and two passing full warmups.
It is not a valid complete eight-run performance result. At the earlier balanced four-run
checkpoint, B was 10.44% slower on wall and used 6.64% more CPU; the user then chose to
reject the experiment. All seven completed warm samples remain in the JSON receipt,
including those that drained after the decision. Do not manufacture a full warm score
from an unbalanced prefix or hide later samples.

All eight cold and seven completed warm runs passed 42,311 tests with no skips, failures,
inventory mismatch or source drift. The rejection is a performance/scope decision, not a
test failure or an excuse to weaken tests. The candidate's earlier all-five correctness
proof remains in the [functional receipt](experimental-functional-62e5.json).
Rejected code does not need the selected-merge coverage/review gate.
