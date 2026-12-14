---
name: vitalgraph-frontend
description: Design, implement and audit VitalGraph's medical research frontend, including exam intake, truthful processing states, focus-and-context visualizers, evidence navigation, history comparison, accessible motion, and performance. Use for all frontend changes; preserve existing Rust/API contracts and clinical safety.
---

# VitalGraph Frontend — Clinical Focus

> **Adaptación al repo (VitalGraph):** el contrato de este proyecto es `docs/design/UI_FOCUS.md` (recorrido, Focus Viewer, gate de latidos) y los criterios
> `specs/UX_ACCEPTANCE.md`. Nombres reales: `web/src/exam/{registry,EcgViewer,viewport}`, `EvidenceInspector`, `ClinicalSources`, `ModelCard`, `web/src/styles/`.
> Reglas del repo que mandan sobre esta skill: tope 300 líneas por archivo de código, sin dependencias nuevas, `pnpm typecheck && pnpm test && pnpm build` y e2e antes de integrar.
> Antes de cambiar el frontend, leé también `.claude/skills/ecg-evidence-contracts/SKILL.md`.

## 1. Start here
- Read root AGENTS.md, README, specs, current routes, API types, renderers, design tokens and tests. Inventory before modifying. Adapt existing components instead of duplicating them.
- Read `IMPLEMENTATION_PROMPT.md` and `UX_ACCEPTANCE.md` in this handoff if present in the repository. The root project rules and actual backend capabilities remain authoritative.
- Preserve Rust-first backend, existing model artifacts, real results and AWS Free plan. Do not introduce a new framework, Python backend, heavy 3D stack or unapproved cloud resource for aesthetics.
- UI is a research demonstration for public or synthetic data, not a medical device. No PHI or real patient uploads in the public hackathon deployment. Do not hide uncertainty or fabricate findings.

## 2. Design identity
- Cinematic, restrained, clinical, precise. Use the supplied reference's dark teal depth, negative space, crisp typography and progressive disclosure, not its literal 3D environment or blocking loader.
- Palette (initial; validate contrast): canvas #0B111B, shell #0E1822, surface #142131, raised #192B3A, border #304358, primary #78DBC5, review #F0BD75, error #E58A8A, info #8FBFE8, foreground #EEF4FA, muted #AABBCD. Keep teal for interaction, amber for review, neutral for negative model output; never imply a healthy patient.
- Typography: existing sans or local/system fallback; mono only for values/IDs. Body 14–16px, secondary 12–14px, headings 20–32px, hero fluid 36–56px. No tiny legal disclaimers. Grid spacing 4/8px, radii 8–12px, clear solid buttons. Primary filled, secondary outline, tertiary text; one primary action per region. Show hover, focus, disabled, loading and error.
- Avoid excessive glass, gradients, glowing borders, continuous particle effects, oversized empty cards, gratuitous charts, card nesting and fake terminal copy. Background motion only optional, low-cost, nonblocking, outside examination view. Prefer CSS/SVG; no new WebGL/3D dependency for the MVP.
- Motion: 150–220ms controls, 200–350ms panel reveal, modest opacity/transform only. Respect prefers-reduced-motion; no autoplay motion in clinical viewer. No flashing, forced intro or artificial delay. Keep keyboard focus visible and restore focus when a drawer/modal closes.

## 3. Required end-to-end journey
1. Home / new analysis: clear product purpose, primary action 'Nuevo análisis', secondary 'Explorar casos de demostración', capabilities and research-only disclaimer. Do not advertise unimplemented modalities as functional.
2. Intake: modality selector driven by capability registry, drag/drop plus accessible file picker or public case selection; accepted formats/units/sample rate/limits based on actual adapter. Show file summary, provenance and validation, then an explicit 'Analizar examen'. Public deployment only supports allowlisted public/synthetic cases unless a safe validated ingestion path for research-only fixtures exists; do not encourage real patient files. No fake uploads.
3. Processing: validate format, assess quality, run actual inference, build evidence, then show result. Stages are shown only as confirmed by real backend events; if API is atomic, display indeterminate 'Analizando examen' with honest text. No fake percentages, timers or cloud labels. Include cancel if supported (otherwise cancel waiting locally and explain), timeout, retry, service error, and stale-response protection via request ID/abort.
4. Workspace: compact result/action above main viewer, right inspector, thin metadata strip, model card and sources below or in tabs/drawers. Default overview then reveal the top supported evidence on explicit action or automatic nonblocking focus after load; retain reset. Evidence stays synchronized with the active case and selection.
5. Finish: 'Nuevo análisis', 'Volver a casos', 'Reanalizar' only when meaningful. Back/forward retains appropriate state; confirm before discarding unsaved input. History for actual local/public sessions only, with timestamps and provenance; no invented studies or persistent medical payloads.

## 4. Workspace layout
- Desktop: adaptive 220px navigation (collapsible) or compact shell; central flexible viewer (min-width:0); right inspector roughly 340–420px, with tabs Hallazgos / Literatura / Copiloto (only if real) and a shared selected evidence state. At 1366x768 prioritize result, viewer and first evidence above fold. No two competing page scrollbars; one intentional scroll region per panel if necessary, no focus trapping. On mobile use stacked cards and accessible drawer/tabs.
- Result: title describes model target, not diagnosis; action and brief reason; quality status and score with explicit noncalibrated meaning. Technical score and model metrics secondary, no percent risk unless calibrated and validated. Distinct positive/negative/indeterminate/abstained/error/loading states; no disease exclusion on negative result.
- Right inspector: first actionable conclusion, measurement cards with human name, actual value/unit, direction, target and contribution magnitude if available; technical detail expandable; source and limitations. Separate model contribution, calculated measurement, and literature. No claim of P-wave absence unless measured. Card click focuses evidence; viewer click selects linked card. For global features highlight contributing intervals/set or label global; never invent a lesion or timestamp.

## 5. Focus-and-context exam renderer
- Implement a shared renderer registry and evidence locator discriminated union: temporal span/channel, image region, table row/field, document range, global. Only ECG renderer enabled initially unless another is genuinely working.
- ECG: preserve raw immutable samples, sampling rate, units and exact sample/time mapping. Overview/minimap uses min/max envelope per pixel bucket (preserve spikes, order extrema) as display-only approximation. Active viewport renders raw samples or extrema-preserving reduction when necessary. No pixelation/interpolation of medical data to imply changes, no preprocessing just to look prettier. Clearly label overview vs detail. Use full-resolution samples for measurements, never downsampled display data.
- Focus lens/slider: movable and resizable time window, keyboard controls and labels; overview context remains muted (opacity 0.25–0.45 for contextual trace only), foreground evidence stays crisp. Detail axis shows exact seconds and calibrated amplitude if provided. No blur on diagnostic signal. On selection move the viewport to real location with optional short transition; preserve full record and reset. If global, fit relevant spans or show global evidence, not fabricated localized highlight.
- Historical overlay: off by default. Only available for genuine authorized comparable historical records or explicitly labeled independent public example comparisons. Display identity, source, units, sampling rate, alignment method and times. Same physical scale when meaningful, no stretching or false timeline; raw/filtered distinguishable; separate panels if incompatible. Current foreground 100%, historical trace adjustable 10–60%, each with legend and toggle. Never treat different public subjects as one patient's history. Overlay never changes predictions. No fabricated history or clinical improvement claim.
- Quality: render localized noise only when real detector provides coordinates; global quality must not masquerade as local. Audit 3 vs 29 R-peak discrepancy across screenshots: full record vs window vs model inputs, record/version, units and filtering. Viewport changes must not alter model results or full-record counts unless explicit reanalysis has separate provenance.
- Controls: zoom +/−, pan, reset, focus next/previous evidence, layer toggles (R peaks, RR, evidence window, quality if available), overview/detail, comparison. Provide labels/tooltips and keyboard equivalent, disable unavailable actions. No forced auto-animation.

## 6. Evidence and literature
- Use actual IDs linking measurement → sample/span → model contribution → clinical reference → review action. Keep global attribution separate from local measurement. In favor/against refers to model target/logit, not a clinical diagnosis. Do not force both categories when empty.
- Reference cards: title/year/source/DOI or stable URL, what it relates to, scope and limitations; DOI identity verification is not content verification. Clearly distinguish dataset attribution from clinical guidance. Use only verified summaries/links permitted by licenses; no full guideline ingestion without rights. Bedrock may explain structured evidence but must not alter scores, fabricate sources, or issue treatment advice. Deterministic human-readable fallback must remain available.

## 7. Performance / accessibility
- Reuse current stack and dependencies. CSS transforms/opacity, static lightweight SVG/CSS background; no new 3D engine. Prefer SVG for manageable series or Canvas for larger traces; profile first. If Canvas use DPR-aware backing store with reasonable cap and keyboard/text alternative; stable mapping and ResizeObserver if needed. Memoize decimation by case/viewport/size, coalesce pointer/slider updates via requestAnimationFrame, stop animation offscreen. Avoid rerendering the whole workspace during dragging.
- No cloud requests for zoom, pan, layer changes, opacity or local history selection. Do not call Bedrock per click. Fetch/cache only permitted case metadata and signals; bounded memory and request aborts. Never cache PHI. Lazy-load optional routes, avoid embedding large fixtures in initial JS, avoid remote blocking fonts.
- Engineering targets, not measured claims: p95 local interaction <100ms, no long tasks >50ms during ordinary dragging where feasible, responsive 1366x768/1920x1080/390px, no full-page horizontal scroll, maintain smooth drag, no console errors. Benchmark before/after on same environment; report actual bundle, requests and interaction times. Do not sacrifice sample correctness for FPS.
- WCAG 2.2 AA target: text contrast, keyboard, visible focus, labels, status live region, no color-only communication. Respect reduced motion as additional design goal. See https://www.w3.org/TR/WCAG22/ and https://www.w3.org/WAI/WCAG22/Techniques/css/C39.

## 8. Finish every change
Update specs, commit small coherent changes, run existing tests/lint/build, verify three real demo cases plus failures, capture desktop/mobile screenshots, record actual metrics, disclose gaps. Do not claim AWS deployment or SageMaker training from a local score. Verify provenance and real training artifact separately. Keep a known-good deployable checkpoint. Do not push secrets or personal data. Do not add P2 features before P0 is working.

## 9. Fase 2 (CP UX-03): requisitos acumulativos

- **Capacidades por contrato:** la web muestra Copiloto y carga solo si `/api/health` lo declara (`capabilities`); sin dato ⇒ apagado. Nada se simula. Contrato: `docs/design/API_FASE2.md`.
- **Inspector:** 3 pestañas Hallazgos / Literatura / Copiloto; lista compacta de factores (nombre comprensible, valor+unidad, dirección, barra divergente centrada en 0); detalle técnico, limitaciones y fuentes plegables y contextuales (chips `[1]`); sin bloques repetidos por fila; texto 14–16 px, interlineado ~1,45, mono solo en números; sin scrolls anidados.
- **Focus Lens 2.0:** vista general con densidad visual reducida (extremos conservados), ventana translúcida con bordes finos y agarraderas discretas (≥ 24 px de área), atajos 2 s · 4 s · 8 s · Todo, etiquetas HTML legibles, arrastre directo, teclado. Prohibido el rectángulo naranja grueso o ensombrecer la señal. Capa "calidad" solo con regiones reales; comparación por opacidad solo con registros compatibles.
- **Estados reales:** skeletons, vacío, error y reintento; nunca métricas, porcentajes ni datos ficticios en producción; "No disponible" para modalidades futuras (atenuadas y deshabilitadas); ECG con color vivo y acción clara.
- **Porcentajes:** solo si el contrato trae `prediction.probability` y no hay abstención ni aviso de integridad.
- **Rendimiento:** cero llamadas cloud por mover lente, zoom o pestañas; sin Three.js, WebGL, WASM ni dependencias pesadas sin necesidad demostrada.

