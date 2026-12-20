Seconds after launch when the first all-black and first editor frames were captured. Frames are polled back to back, about 0.04 to 0.1 s apart. No input is sent.

## Slowed: one CPU (taskset -c 0), LP_NUM_THREADS=1, MESA_SHADER_CACHE_DISABLE=true

| Build | Run | Black at | Editor at |
|---|---|---|---|
| before 9b6299b | before-slow-1 | 0.785 | 1.024 |
| before 9b6299b | before-slow-2 | 0.76 | 1.224 |
| before 9b6299b | before-slow-3 | 0.753 | 5.441 |
| before 9b6299b | rate-9b6299b-4 | 0.773 | 1.046 |
| before 9b6299b | rate-9b6299b-5 | 0.8 | 1.079 |
| before 9b6299b | rate-9b6299b-6 | 0.766 | 1.259 |
| before 9b6299b | rate-9b6299b-7 | 0.771 | 1.465 |
| before 9b6299b | rate-9b6299b-8 | 0.762 | 1.255 |
| before 9b6299b | rate-9b6299b-9 | 0.745 | 1.044 |
| before 9b6299b | rate-9b6299b-10 | 0.798 | 1.077 |
| before 9b6299b | rate-9b6299b-11 | 0.76 | 1.224 |
| after ab2c848 | B-slow-1 | 1.031 | 1.689 |
| after ab2c848 | B-slow-2 | 0.767 | 1.079 |
| after ab2c848 | B-slow-3 | 0.82 | 1.276 |
| after ab2c848 | B-slow-4 | 0.808 | 1.096 |
| after ab2c848 | B-slow-5 | 0.815 | 1.324 |
| after ab2c848 | B-slow-6 | 0.799 | 1.425 |
| after ab2c848 | B-slow-7 | 0.794 | 1.183 |
| after ab2c848 | B-slow-8 | 0.787 | 1.27 |
| after ab2c848 | B-slow-9 | 0.81 | 0.999 |
| after ab2c848 | B-slow-10 | 0.817 | 1.276 |
| after ab2c848 | B-slow-11 | 0.82 | 1.166 |
| after ab2c848 | B-slow-12 | 0.792 | 1.352 |

## Normal

| Build | Run | Black at | Editor at |
|---|---|---|---|
| before 9b6299b | before-warm-1 | 4.349 | 4.554 |
| before 9b6299b | before-warm-2 | 0.876 | 1.547 |
| before 9b6299b | before-warm-3 | 0.723 | 1.061 |
| after ab2c848 | B-warm-1 | 0.705 | 1.397 |
| after ab2c848 | B-warm-2 | 0.775 | 0.912 |
| after ab2c848 | B-warm-3 | 0.657 | 1.43 |

