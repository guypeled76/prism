# T3. On-device model

[← Technology validation](README.md)

**Verdict: Go on the phone after a spike; optional in the browser.** The model family stays **Gemma 4** (E2B, and E4B where memory allows). The runtime changes: llama.cpp would need native Rust on the phone, which the web view app does not have. Google's LiteRT-LM has a Kotlin library that sits behind the same kind of bridge as sign-in, and a web API for the browser.

## Runtimes

| Deployment | Runtime | Status |
| --- | --- | --- |
| App | `com.google.ai.edge.litertlm:litertlm-android`, in the `Model` class | Official Android library; pin a version |
| Website, extension | `@litert-lm/core`, WebGPU | Early preview, text only, about 2 GB for E2B |
| Fallback on some phones | Gemini Nano through Android AICore | No download; selected devices |

The website and the extension are different origins, so each downloads its own copy of the model. In the browser the download is therefore opt-in.

## What is asked of it

| Task | How often | Difficulty for a small model |
| --- | --- | --- |
| Classify captured text | Many a day | Low |
| Split a step (*Smaller*) | Many a day | Low |
| Nudge and reward wording | Several a day | Low |
| Acknowledge and tag a journal entry | Several a day | Low to medium |
| Cards from a passage, grading a short answer | Daily | Medium |
| Rank today's plan, infer traits from a day | Daily | Medium, with the constraints held by rules |
| Tutoring, knowledge map of a course | Rare | High: better with [Claude](cloud-llm.md) |

A page cannot run a model in the background, so trait inference and pre-splitting happen while the app is open, preferably on a charger.

## Reliability

- One narrow task per call, with examples.
- Output is validated against a JSON schema made from the Rust types; an invalid answer is retried once, then the rule path is used.
- A fixed set of 200 to 500 real inputs compares models and catches regressions.

## Risks

| Risk | Mitigation |
| --- | --- |
| Several GB before it is useful | Everything works by rules meanwhile; download on Wi-Fi |
| Older phones lack memory | E2B only below 8 GB; rules or Claude below 6 GB |
| No constrained decoding in a runtime | Validate and retry; measure in the spike |
| Crisis detection | Never a model's job: checks in code |

## Spike

LiteRT-LM in the web view app on a mid-range phone, then the web API in Chrome.

Pass: at least 95% schema-valid on first try and 90% correct classification; *Smaller* under 2 s; 30 minutes of mixed use under 5% battery.
