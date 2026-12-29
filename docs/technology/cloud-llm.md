# T7. Claude with the user's own key

[← Technology validation](README.md)

**Verdict: Go, opt-in.** For jobs a phone does badly, above all the knowledge map of a course, Prism calls Claude directly from the device with the user's own API key. The earlier plan had a relay to hold Prism's key; with no server, there is none.

## How

- The Claude API accepts browser calls that send `anthropic-dangerous-direct-browser-access: true`. The extension and website call it from Rust with `fetch`; the app's web view adds `api.anthropic.com` to the hosts it allows.
- The user pastes a key in Settings. It is kept on that device only: not in Drive, not in backups. The screen says that a key can spend money, and suggests a separate key with a spend limit.
- Answers use structured output with the same JSON schemas as the on-device model, and citations for study material.
- Long jobs use the Message Batches API at half price; the batch ID is saved and the result collected at a later open.

## Which jobs

| Job | Model | Sent |
| --- | --- | --- |
| Knowledge map and exam weights | Claude Opus 5.6 | Course material |
| Lessons and cards in bulk | Claude Sonnet 5.6, Haiku 5.5 for flashcards | One concept and its passages |
| Handwritten notes, diagrams | Claude Sonnet 5.6 | Images |
| Long tutoring | Claude Sonnet 5.6 | One concept, its passages, the chat |
| Everyday calls, if the user chooses Claude instead of a local model | Claude Haiku 5.5 | The text of that task |

Journal entries, trait scores, state and the event log are not sent, except that with "use Claude for everyday tasks" the text being worked on is, which may be a journal entry. That is a separate switch, off by default.

## Cost to the user

Prices per million tokens, from Anthropic's [pricing page](https://platform.claude.com/docs/en/about-claude/pricing), Dec 2026:

| Model | Input | Output |
| --- | --- | --- |
| Claude Opus 5.6 | $4 | $20 |
| Claude Sonnet 5.6 | $2 | $10 |
| Claude Haiku 5.5 (prompts up to 100K) | $0.10 | $0.50 |

Batches are half price. Estimated per course: about $0.85 for the map and $1.75 for lessons and cards in batch mode. A cost estimate is shown before each job.

## The catch

Most users do not have an API key and will not make one. This fits the author and early testers, not a public release. If Prism is offered to others, the choice is between staying local-first and keyless, or adding the stateless relay with accounts and billing, which means running a server ([roadmap](../design/roadmap.md)).

## Without it

The map starts from the syllabus headings; a local model fills it chapter by chapter while the app is open, labelled as a draft.

## Spike

Maps of three real courses with Claude and with the on-device model. Pass: at least 90% of concepts cite a passage that supports them; reviewers clearly prefer Claude's map on 2 of 3, else drop the job; batch cost under $2 a course.
