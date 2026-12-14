# UX acceptance — VitalGraph Focus

P0 means release blocker; P1 means enhancement after the working flow.

| ID | Test | Expected |
|---|---|---|
| UX-01 P0 | Open public app | Home or new-analysis route loads; primary CTA; research-only notice; no blocking cinematic intro |
| UX-02 P0 | Select approved public case | Metadata, source, supported modality and action are visible; no fake upload |
| UX-03 P0 | Invalid/unsupported input | Clear error and recoverable state; no inference; public app does not accept real patient records |
| UX-04 P0 | Analyze | Real API call, truthful status, no fictitious progress; correct case result |
| UX-05 P0 | Switch case during request | Stale response cannot overwrite active case |
| UX-06 P0 | Flagged / negative / noisy | Distinct actionable states; no diagnosis, no reassurance from negative; abstention without score/class conclusion |
| UX-07 P0 | Select localized evidence | Correct viewport and linked measurement; selecting plotted target updates inspector |
| UX-08 P0 | Select global evidence | Global scope visible; no invented exact lesion; related intervals only when backed by actual measurement |
| UX-09 P0 | Drag/zoom/reset 20 times | No new cloud requests; correct time/amplitude mapping; full record and prediction unchanged |
| UX-10 P0 | Overview vs detail | Same source; extrema preserved in overview; detail uses original data; no decorative filtering |
| UX-11 P0 | Read evidence | Plain-language label, actual value/unit where present, contribution/target, limitations; technical terms secondary |
| UX-12 P0 | Read source | Reference opens; context vs validation distinguished; DOI verification not misrepresented |
| UX-13 P0 | Reanalyze / new case | State resets appropriately; no stale highlight, citation, or score |
| UX-14 P0 | API failure | Visible recovery, no fake model result; retry works when backend returns |
| UX-15 P0 | Keyboard, reduced motion, mobile | Focus visible, accessible controls/status, no forced animation or page overflow |
| UX-16 P0 | Audit quality | Explain 3 vs 29 R peaks with record/window/version provenance or log blocker; never silently overwrite |
| UX-17 P0 | Deploy and training proof | Public URL uses real API; SageMaker artifact/job or notebook provenance recorded; no local model misrepresentation |
| UX-18 P1 | Compare | Genuine comparable records only; label source and alignment; opacity local; no artificial history |
| UX-19 P1 | History | Actual permitted sessions, empty state and clear history action; no personal data persistence |
| UX-20 P0 | Release report | Existing tests/lint/build pass or failures disclosed, screenshots and measured baseline; no claims of unmeasured speed |

Performance targets to test, not promises: p95 local interaction <100ms, no long tasks >50ms during ordinary drag where feasible, no extra network on viewer interaction; document device/browser, dataset and method. Scope can be reduced if deadlines demand; preserve the actual SageMaker requirement and complete working flow.

Estado de cumplimiento: se completa en `docs/audit/UI_FOCUS_REPORT.md` (cumple / parcial / diferido, con evidencia).
