# T5. Local text to speech

[← Technology validation](README.md)

**Verdict: Go with system voices; neural voices later.** The browser's speech API covers the website and extension. An Android web view has no speech synthesis, so the app uses Android's `TextToSpeech` through a small bridge. Neither needs a download. The neural engines below are an optional later improvement.

## Where the design uses speech

- **Audio mode** lessons in [study mode](../design/study-mode.md): listen and answer by voice, for walking, stimming or low visual tolerance.
- Reading the Now card, bite cards and transition warnings aloud on request.
- A body-doubling companion voice (later phase).

Speech must be calm, clear, adjustable in speed, and must never be the only channel (captions always shown).

## Options

| Engine | Model size | Quality | Languages | Runtime | Licence |
| --- | --- | --- | --- | --- | --- |
| **Kokoro-82M** | ~80 MB (quantized) to ~330 MB | High, natural prosody | English strongest; several others | ONNX via `ort`; sherpa-onnx; kokoro-js on the web | Apache 2.0 |
| **Piper** | 20 to 100 MB per voice | Good, slightly robotic | Many (30+), many voices | ONNX via `ort`; sherpa-onnx | MIT (engine); voice licences vary |
| sherpa-onnx (wrapper for Kokoro, Piper, Matcha, others) | per model | per model | per model | C API with Rust bindings (`sherpa-rs`); iOS, Android, desktop, WASM | Apache 2.0 |
| OS voices (AVSpeechSynthesizer, Android TextToSpeech, Web Speech API) | none | Varies, often good on iOS | Many | Native plugin / browser API | n/a |

**Recommendation:** system voices first. If they prove too harsh for audio lessons, add Kokoro in the browser (kokoro-js) and through sherpa-onnx's Android library.

## Notes

- Grapheme-to-phoneme conversion (espeak-ng in most pipelines) is the fiddly part to package for iOS and WASM; sherpa-onnx bundles it.
- Streaming by sentence keeps time-to-first-audio short even on slow devices.
- Voice input (the other half of audio mode and voice capture) is a separate question; Whisper-class models (whisper.cpp, ~40 to 150 MB for tiny / base) or OS speech recognition are the candidates, and should get their own validation.

## Risks

| Risk | Mitigation |
| --- | --- |
| Pronunciation of course-specific terms (stats, medicine) | User-editable pronunciation dictionary; fall back to OS voice |
| Sensory sensitivity to certain voices | Several voices, speed and pitch controls, preview before choosing |
| Download size per language | One default voice bundled or downloaded with the LLM; others on demand |

## Spike

Read three bite cards with the system voice on a phone and in Chrome. Pass: audio starts within 500 ms and a listener finds it comfortable for five minutes.
