# T6. Local image generation

[← Technology validation](README.md)

**Verdict: Dropped from the plan.** With a web view app and a browser UI there is no good runtime for it, and the design never depended on it. Art is a curated asset set, combined procedurally. The research below is kept for reference.

## Where images could help

| Use | Value | Can be done without generation? |
| --- | --- | --- |
| Companion creature / plant variations and cosmetic drops ([gamification](../design/gamification.md)) | Novelty, surprise | Yes: a large hand-made or pre-generated asset set, combined procedurally |
| Interest-bridged analogy illustrations in [study mode](../design/study-mode.md) | Makes abstract ideas concrete | Partly: diagrams from code (Mermaid, SVG) are more accurate for most concepts |
| Visual cues for steps ("open the laptop") | Helps low working memory | Yes: icon library |
| Quest map art personalised to the quest | Motivation | Yes: themed templates |

Generated images are also a risk for accuracy (wrong diagrams in study content) and for sensory load (busy, high-contrast imagery), which the calm-by-default principle argues against.

## Options

| Option | Model size | Speed (planning numbers) | Runtime | Notes |
| --- | --- | --- | --- | --- |
| **SD-Turbo / SDXL-Turbo class (1 to 4 steps)** | ~1 to 2 GB (fp16 / quantized) | A few seconds per 512 px image on recent phone NPUs and Apple Silicon | `candle` (has Stable Diffusion and Turbo examples), stable-diffusion.cpp (Rust bindings exist), Core ML on iOS, ONNX Runtime | Best speed / quality for on-device |
| Stable Diffusion 1.5 + LCM / distilled variants | ~1 GB | Seconds with 4 to 8 steps | Same | Huge ecosystem of styles; older quality |
| FLUX.1-schnell, SD3-class | 6 GB+ | Too slow / large for phones | Desktop GPU only | Desktop-only "high quality" option at most |
| WebGPU in the browser (ONNX Runtime Web) | ~1 to 2 GB download | Tens of seconds on many machines | JS interop | Experimental; desktop Chrome only in practice |

Licences differ (the Turbo models carry non-commercial or community licences at time of writing); a commercial-use licence is a hard requirement and must be checked first.

## Recommendation

Do not build it. Use code-drawn diagrams for study content and hand-made assets for the companion and quest maps.
