# Reference resource sample

December 19, 2026 · Linux x86-64 · passive observation only. Thirteen readings spaced approximately five seconds apart across 60.51 seconds. Guest launch allocation **2,048 MiB**. No guest-side pressure, clock, readiness or delivery probes. Workload uncontrolled; this is neither an idle benchmark nor Bluebox performance.

| Service scope | Median RSS | Median PSS | Swap PSS | CPU, one core |
|---|---:|---:|---:|---:|
| Runtime service | 1,963.11 | 1,866.70 | 66.83 | 8.898% |
| Bridge | 11.00 | 9.88 | 1.88 | 0.258% |
| Bridge tray | 17.11 | 12.35 | 8.02 | 0.015% |
| Simultaneous total | 1,991.22 | 1,888.93 | 76.73 | 9.17% |

Memory in MiB. Totals are medians of simultaneous sums; rounding and medians need not add. Resident proportional share ranged from 1,886.14 to 1,890.52 MiB. Combined median memory charged to the three cgroups was **1,994.53 MiB**, not a number to add to PSS. CPU was about 0.76% of 12 logical CPUs. The observed disk file occupied 30.54 GiB of host blocks at 31.35 GiB file length; neither number is virtual capacity.

## How to interpret this

The guest budget is addressable guest RAM, not an extra cost to put on top of process memory. PSS apportions resident shared pages; RSS can count them repeatedly. Swap is shown separately. Cgroup memory also accounts for other charges such as cache. Excluded: unrelated desktop clients, external automation, system-wide overhead and any viewer outside these units. This does not measure the whole machine's incremental cost.[25]

## Repeatable method for a future test

Identify the three service control groups; enumerate their processes at each sample. Sum RSS, PSS and SwapPss from process smaps rollups; collect memory.current separately. Divide the aggregate cpu.stat usage change by monotonic elapsed time in the same units. Reject a window if membership is ambiguous or a counter resets. Repeat with matched pre-start and post-stop baselines and include every packaged child. Do not collect command lines, environment dumps or message traffic.
