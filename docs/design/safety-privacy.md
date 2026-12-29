# 11. Safety, privacy and ethics

[← Design index](../design.md)

Prism handles health-adjacent, emotionally sensitive data for a vulnerable group, so it is designed as a support tool, never a diagnostic or treatment device, with privacy and user control as hard requirements.

- **Not a medical device.** No diagnosis, no medication advice. Trait language is descriptive and strengths-based. Medication timing is a user-entered schedule only.
- **Crisis handling.** Deterministic keyword and classifier checks on free text (outside the LLM's discretion) route to local crisis resources; the LLM is also instructed to recognise distress and step back from productivity framing.
- **Burnout over productivity.** When burnout risk is high, the agent's objective switches from "complete tasks" to "protect capacity". Success metrics include rest, not only output.
- **No dark patterns.** No streak guilt, no purchasable rewards, no loot boxes, no engagement-maximising notifications. Time-in-app is not a success metric.
- **Journal privacy.** Journal entries are the most personal data in the app. Any entry can be marked "just for me" (never analysed or used as evidence), analysis can be switched off for the whole journal, and deleting an entry removes it from all inferences.
- **Transparency.** Every inference (trait, state, plan change) has a "why?" view with the evidence. The user can edit or delete any of it.
- **Data minimisation and control.** Location, microphone and calendar data are opt-in, per feature. Full export and full delete at any time. Prism has no server, so it holds no user data. No data sold or used for ads.
- **Cloud is the user's choice.** With no key, nothing is sent to a model provider. With the user's own key, only what [T7](../technology/cloud-llm.md) lists is sent, under the terms of their Anthropic account, and Settings → Data lists every job.
- **Encryption.** Files are encrypted before they go to Drive. The copy on the device relies on the device's own protection.
- **Neurodiversity-affirming review.** Copy, traits and mechanics are reviewed with autistic and ADHD advisors and a clinician before launch; the knowledge base cites sources and is versioned.
- **Age.** 16+ at launch; a teen version would need guardian and school considerations.
- **Regulatory.** GDPR / UK GDPR and equivalent; health-data handling assessed per market (e.g. special category data under GDPR).
