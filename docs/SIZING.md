# Sizing

## Measured (Citadel, 2026-12-23, machine busy, lowest priority)

One universe: about 100 to 300 people, 1000 years, **0.7 s, 17 MB RAM, about 90 KB on disk**. 400 universes
(200 pairs) would be about 5 CPU minutes at that rate. Citadel (8 threads, 22 GB) is not the limit.
The same seed gives a byte-identical file on the Mac and on Citadel.

## How big a world (measured on Citadel, 2026-12-24, engine v2)

| World | Peak people | Time | Memory |
|---|---|---|---|
| 10,000 towns, 300 years, 4 cores | 5.5 million | 16 s | 0.46 GB |
| 183,000 towns, 200 years, 4 cores | **99.8 million** | 7 min, 24 cooling pauses | 8.4 GB |

A person is 64 bytes (200 in v1); with room for births and towns, plan 90.

**Heat is the first limit, not memory.** At full load 6 cores reached 88 C and 4 cores reached 90 C in about two minutes. So `pu world`
pauses at 82 C and goes on at 77 C. Since 2026-12-24 every `pu run` does the same: four in a row had reached 93 C.
The CPU can jump from 80 to 90 C in a second, so short peaks above 82 still happen. If other work keeps Citadel
warm, a run takes turns with it and needs minutes, not seconds. `PU_CPUS=2` makes less heat.

| Target | Memory | On Citadel |
|---|---|---|
| 100 million | 8.4 GB | yes, measured |
| about 140 million | 12 GB | the ceiling I recommend: 4 GB or more stays free for Immich, Samba, DNS |
| 200 million | 18 GB | no: that is all the free memory, one busy moment kills something |
| 1 billion | about 90 GB | no: needs a rented 128 GB machine (not priced) or one simulated person standing for ten |

**What size to use.** Size does not make a result truer. 5000 pairs of small worlds take 20 s and give a verdict; one giant world is a
single history. Use small pairs for every hypothesis, 1 to 5 million people when the question is about distance or crowds, and
100 million only as a showcase. A run that is stopped starts again from zero: there is no checkpoint yet.

Small worlds: 10,000 histories of 1000 years in about 20 s on 4 cores. The dashboard holds about 28 universes in its server's 2 MB limit.

## With AI souls (estimate, not run)

The engine is free; the model is the whole cost. USD, list prices read 2026-12, no caching or batch discount counted.

| Setup | Calls | Tokens in / out per call (assumed) | Haiku 5.5 | DeepSeek Flash off-peak / peak | Sonnet 5.6 | Opus 5.6 |
|---|---|---|---|---|---|---|
| 6 leaders, 1 choice per 10 years, 1000 years | 600 | 1500 / 400 | $0.21 | $0.28 / $0.56 | $4.20 | $8.40 |
| 30 people with memory, 1 choice a year, 100 years | 3000 | 4000 / 400 | $1.80 | $2.52 / $5.04 | $36 | $72 |

Prices per million tokens in / out: Haiku 5.5 $0.10 / $0.50, DeepSeek Flash (`deepseek-flash`) $0.15 / $0.60 off-peak and double at
peak, Sonnet 5.6 $2 / $10, Opus 5.6 $4 / $20. DeepSeek cached input is $0.003 off-peak. Peak is 01:00-04:00 and 06:00-10:00 UTC on
weekdays, so 20:00-23:00 and 01:00-05:00 in Montreal in winter. Source: https://api-docs.deepseek.com/quick_start/pricing

**Every person an AI?** No. At the first row's call size, Haiku costs about $0.35 per thousand decisions. One decision a year each:
100 million people is about $35,000 per simulated year, 1 billion about $350,000. Rules for the crowd, AI for a few leaders.

**On the subscription, now.** Scripts cannot use the desktop app's sign-in, subagents can. Pilot on 2026-12-23: a Haiku subagent played
six leaders for 100 years, 10 rounds, 50 seconds, 86,000 tokens in total. `./pu lead` does the same without a subagent
after `claude auth login` in a terminal (tested with a stand-in for Claude, the live call not yet: no sign-in on this machine).
**Later, API:** same script, same files.

## Podman + Rust setup

Follows `~/homelab/podman/PLAYBOOK.md` ("Rust only for apps Karem writes"), but this is a batch job, not a service:
no port, no account, no switch-over.

- Engine as one static Rust binary in an empty image, so there is no base image to pull.
- `podman run --rm --network=none --read-only`, nothing writable: results come out on standard output, CPU and memory limits.
- The AI caller is a separate process outside that box: the engine never holds the API key or a network.

Citadel is normally off 22:00 to 07:00: start big worlds in the day.
