# Stock warm UI baseline — 0.8.9 versus 0.8.10

All eight measured full-suite runs pass **7,551 tests with zero failures or skips**.
A is verified published0.8.9 (`50db8716…`). B is stock ordinary0.8.10 (`3a96f514…`),
source `0a381fb68046edd3133ced0bad80a5360556faa1`, with DOM `62e5ae81`.
No experimental code enters B. Both full unmeasured warmups pass too.

Four workers; independent warmed cache/TMP paths; exact `A B B A B A A B`.
No cold runs. Every value is retained in [the JSON receipt](stock-ui-warm-62e5.json).

| Metric | A: 0.8.9 | B: stock 0.8.10 | B change |
| --- | ---: | ---: | ---: |
| Median wall | 34.755s | 34.365s | -1.12% |
| Median CPU | 174.87s | 172.43s | -1.40% |
| Mean wall | 33.8025s | 34.7300s | +2.74% |
| Median maximum RSS | 1289.70MiB | 1302.50MiB | +0.99% |

Positive change means more time/resources.

| Slot | Side | Wall seconds | CPU seconds |
| --- | --- | ---: | ---: |
| 0 | A | 37.33 | 186.91 |
| 1 | B | 34.45 | 173.75 |
| 2 | B | 32.75 | 166.17 |
| 3 | A | 36.57 | 184.26 |
| 4 | B | 37.44 | 187.43 |
| 5 | A | 28.37 | 143.59 |
| 6 | A | 32.94 | 165.48 |
| 7 | B | 34.28 | 171.11 |

## Interpretation and limits

This block is near neutral. The median favors0.8.10 by1.12%, while the mean favors0.8.9
by2.74%; neighboring pairs split two faster and two slower. The earlier approximately24%
warm UI loss on811f is not reproduced here. This is not a firm1%speed win or proof that
every workload is regression-free. Keep the whole range; no trimming or replacement runs.

The trial coordinator was paused after its active build finished. Parent local heavy jobs
were off. Filesystem-event activity was allowed to settle after cache copies and was below
the recorded threshold before measured runs. Other Node/VM activity still appeared in the
pre-block interval sample. These checks are not continuous monitoring or an idle-host guarantee.

The ordinary62e5 control stays frozen for the five independent experiments. Their A/B
comparisons use this same stock0.8.10 executable as A and one verified candidate as B.
This version block is a sanity baseline, not evidence that any experiment wins. Earlier
[811f version results](sanity-811f-final.md) remain tied to their original source graph.
