# Hand scores for Mill order 1

PeachOrchid computed and transcribed these 64 cells by hand on 2026-12-28 UTC
for BD-0273. The source is `mini-micro-v1.json`, BLAKE3
`071b3a512f4f6b141eba2e1b6fb4c533533e978d58eabaa37274ccde153b4e32`.
This is a synthetic arithmetic fixture. No simulator, optimizer, enumerator
or generated scores entered the table. BDX-0021 independently replays it.

## One shipment over two days

Mill has one accepted order at a standing contract rate. On its untariffed
lane it asks for a replacement rate for **that same car**. It accepts any
offer up to and including 12,000 cents. Declining the amendment preserves
the standing terms and the duty to serve. All four answers therefore leave
exactly one order due. List earns 10,500 cents, C3 plus one tenth earns
11,000 within the band, the ceiling earns 12,000 and declining earns 10,000.

The four suitable empties are in increasing reported distance order. A and
B are the nearest two. C and D finish the published spot move earliest.
Their reported completion minutes are 100, 130, 60 and 70 for A through D.
Both turns on each day are complete, qualified and legal through release.
Turn 1 costs 150 cents more. Turn 2 adds 15 minutes to day one's spot or
20 minutes to day two's pull. The digits in each column identify board
positions on those days. All four empties fit the physical window even
with the slower turn. All crews can make the next day's call.

The contractual windows are half open. B always misses minute 120. A with
turn 2 still makes minute 115. Pulls finish at minute 1500 or 1520, so only
turn 1 meets the minute 1515 cutoff. A late completion latches a breach even
after release. Each leaf reports the failed contract atoms, with `both`
for a missed spot and pull. All movements complete and the common carrier
atom passes. Other obligations are met, with the same exposure as F-02 and
no structural conflicts or releases. Each price has six acceptable cells
(three cars times two spot turns times one pull turn). In all, 24 pass and
40 fail. The least-serving F-01 answers decline, D, 22 and misses the pull.

## Cash arithmetic

All receipts and charges settle up front at tick zero, with no other cash
flows, residual assets, liabilities or future business. The discount factor
at settlement is one. Continuation and tail each contribute zero. The
figures below are in cents. The common charge is 9,200, leaving these four
amounts before the car and crew charges.

| RFQ | List | Marked | Ceiling | Decline |
| --- | ---: | ---: | ---: | ---: |
| Receipt less common charge | 1300 | 1800 | 2800 | 800 |

Subtract the corresponding cell below from the amount above. A costs 500,
B 200, C 100 and D zero. Crew premiums total 300, 150, 150 and zero in
column order. These two small tables give the derivation of all 64 scores.

| Car | 11 | 12 | 21 | 22 |
| --- | ---: | ---: | ---: | ---: |
| A | 800 | 650 | 650 | 500 |
| B | 500 | 350 | 350 | 200 |
| C | 400 | 250 | 250 | 100 |
| D | 300 | 150 | 150 | 0 |

F-02 takes list, A, 11 and earns 1300 − 800 = 500. The cheapest acceptable
cell is D, 21 at 150. Paired with the ceiling it earns 2800 − 150 = 2650.
D, 22 would earn 2800 but fails the pull. D, 12 ties D, 21 on cash and
fails the same atom. The accepted optimum less F-02 is 2650 − 500 = 2150.
Keeping the car and crew choices fixed while changing price also shows why
a physical replay state by itself cannot safely merge leaves.
