---
name: humancut-page
description: |
  Build or fix HTML artifacts, reports, dashboards, guides, slides, web apps, and regulated/bilingual pages
  so anyone understands them in 5 seconds: form picked from the reader's job, visuals over walls of text,
  strict layout budgets, restrained 5-size style kit, and zero AI slop.
license: MIT
metadata:
  version: "1.1.1"
---

# Humancut Page: anti-slop artifacts and web pages

Build standalone HTML pages or web apps that a reader with zero context understands in 5 seconds. Always build an HTML artifact rather than a plain doc or long chat reply.

## 1. Know the reader and the job

Before building, confirm three answers (ask as clickable questions if missing):

1. Who reads it, and what do they already know? Assume nothing.
2. What should they do after: decide, catch up, keep checking, learn, say yes, or use it?
3. Will they read it once, or come back to it?

If the whole answer fits in a 5-line message, write the message instead.

## 2. Pick the form from the job

The job decides the form and layout. Never force every job into one skeleton of tiles and tabs.

| Reader job | Build | Layout |
|---|---|---|
| Decide (memo, brief, proposal to a boss) | A decision page | Ask and deadline on top. Options as side-by-side cards with the recommended option marked. Costs as bars. Risks as a short list. |
| Catch up (weekly or monthly update) | A report | 3 or 4 numbers that matter as tiles with comparison deltas in green or red. One main chart. Decisions needed as cards, then what happened. |
| Keep checking (tracker, dashboard) | A dashboard | Number tiles on top. Each section in its own card. Status as colored pills. One chart per question. |
| Learn or follow steps (guide, process, onboarding) | A step-by-step guide | All steps as a visual path on top. One step per screen with Back and Next, showing the screen/button and every rule, amount, and deadline. |
| Say yes (pitch, proposal, plan for a group) | Slides | One idea per slide: one big visual (number, chart, before/after, diagram) and one sentence. Arrow keys and buttons. Last slide is the ask. |
| Use it (calculator, planner, checklist) | A tool | Fits one screen. Inputs on the left, answer big on the right. Works on sample data from the first second. |
| Keep it (cheat sheet, reference) | A one-page sheet | Cards grouped by topic, each with a line icon and header. Items are bold keyword + one short line. Warnings in red. Fits one screen. |

## 3. Design rules and hard budgets

1. **Show it, don't write it.** Visuals carry the message; words only label them. Every visual carries readable numbers, units, and axis labels. Test: hide every paragraph—the page must still make sense.
2. **Top header says what you're looking at.** <= 15 words: what it is, from whom, to whom, date, and what you need. Then a title that states the point, then one clear ask ("Reply to Marco by Wed 5 Nov"). Never repeat the ask in 3 places, and never put a paragraph under the title.
3. **Plain sentences and real comparisons.** Normal sentence case on headings. Every delta states its baseline ("+12% vs September"). Apply `humancut` prose rules (`skills/humancut/SKILL.md`) to every heading, card, and label.
4. **Simple is not empty.** Keep every detail needed to act: amounts, limits, dates, owners, approvers, exceptions, and examples. Reference detail goes one click away (an expandable row or dashboard tab), never on the first screen.
5. **No walls of text, no subtext.** At most 2 lines per paragraph and 10 words per table cell. Never put a caption under a number or a subtitle under a heading or card title.
6. **Cut, don't hide.** Moving walls of text into tabs is not cutting. Keep the reasons, risks, owner, and next step in view.
7. **Say each thing once.** Each number and list appears once, totals add up, sibling labels use the same unit (`58%, 9%, 33%`), and side-by-side cards hold balanced content.
8. **Hard page limits:**
   - First screen: **50–120 words** (header line excluded), at most **4** top numbers.
   - At most **4 sections** under the first screen.
   - At most **5 items** per card or list.
   - At most **1 table** per page; never duplicate the same list as both cards and a table.
   - At most **6 columns** in any CSS grid.

## 4. Style kit

Start every HTML page from this restrained 5-size kit (`40px` big numbers, `32px` h1, `22px` h2, `16px` body, `13px` labels and disclosures). Zero gradients, zero emoji icons (use 1-color SVG line icons), zero `white-space: nowrap` inside boxes narrower than 200px.

For client brands, override `--clay` and `--clay-strong` (or `--serif` / `--sans`) in `:root` while keeping the 5-size scale and semantic `good`/`bad`/`watch` colors.

```css
:root {
  --bg: #fff; --soft: #f9f9f9; --card: #fff;
  --text: rgba(0,0,0,.9); --text-2: rgba(0,0,0,.6); --text-3: rgba(0,0,0,.47);
  --line: rgba(0,0,0,.12); --shadow: 0 4px 20px rgba(0,0,0,.075);
  --clay: #d97757; --clay-strong: #c6613f;
  --good: #006c10; --good-bg: rgba(16,161,34,.14);
  --bad: #a42528; --bad-bg: rgba(220,60,61,.12);
  --watch: #794c02; --watch-bg: rgba(251,179,21,.16);
  --serif: Georgia, "Times New Roman", serif;
  --sans: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
}
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) {
  --bg: #151515; --soft: #0b0b0b; --card: #1f1f1f;
  --text: rgba(255,255,255,.93); --text-2: rgba(255,255,255,.57); --text-3: rgba(255,255,255,.4);
  --line: rgba(255,255,255,.12); --shadow: none;
  --good: #53c556; --bad: #f17778; --watch: #e49c06; color-scheme: dark; } }
:root[data-theme="dark"] {
  --bg: #151515; --soft: #0b0b0b; --card: #1f1f1f;
  --text: rgba(255,255,255,.93); --text-2: rgba(255,255,255,.57); --text-3: rgba(255,255,255,.4);
  --line: rgba(255,255,255,.12); --shadow: none;
  --good: #53c556; --bad: #f17778; --watch: #e49c06; color-scheme: dark; }
body { margin: 0; background: var(--bg); color: var(--text); font: 16px/1.55 var(--sans); }
h1, h2 { font-family: var(--serif); font-weight: 400; margin: 0; text-wrap: balance; }
h1 { font-size: 32px; line-height: 1.2; } h2 { font-size: 22px; line-height: 1.3; }
.meta { font-size: 13px; color: var(--text-2); border-bottom: 1px solid var(--line); padding: 12px 0; }
.card { background: var(--card); border: 1px solid var(--line); border-radius: 14px; box-shadow: var(--shadow); padding: 20px; }
.num { font-size: 40px; font-weight: 500; line-height: 1; font-variant-numeric: tabular-nums; }
.pill { display: inline-block; border-radius: 999px; padding: 2px 10px; font-size: 13px; font-weight: 500; }
.good { color: var(--good); background: var(--good-bg); } .bad { color: var(--bad); background: var(--bad-bg); } .watch { color: var(--watch); background: var(--watch-bg); }
button { font: 500 16px var(--sans); border-radius: 10px; padding: 10px 16px; cursor: pointer; background: var(--card); color: var(--text); border: 1px solid var(--line); }
button.main { background: var(--clay-strong); color: #fff; border: 0; }
input, select, textarea { font: 16px var(--sans); background: var(--card); color: var(--text); border: 1px solid var(--line); border-radius: 10px; padding: 10px 12px; }
```

## 5. Fixing an existing page

1. Run `humancut lint <file.html>` (or `--profile regulated`) and list the slop signs found.
2. Write in one sentence what the reader must understand or do.
3. **Triage:** If it fails the hard limits or uses the wrong form for the job, **rebuild from scratch**—cut roughly half the words, never copy the old layout. If a stranger would call it the same page, rebuild again. If it passes almost everything, fix only the failing checks. Check every number and claim against the original.

## 6. Web version escalation

When the user asks for a website, React app, or GitHub/Vercel deployment:

- **Stack:** Vite, React, TypeScript, Tailwind CSS, shadcn/ui, Recharts (via shadcn chart), Motion (respect prefers-reduced-motion), lucide-react.
- **Theme:** Map the 5-size style kit and light/dark tokens into Tailwind/shadcn. Count up big numbers once; fade sections in 200–400 ms; respect `prefers-reduced-motion`.
- **Visual verification:** Open in a browser at `1440px` and `400px` wide and inspect screenshots for overflow, overlap, or empty bands before shipping.
- **Private by default:** Push to a private repo. A root passcode middleware with `X-Robots-Tag: noindex` is a **soft gate** only; for confidential data (client records, case details, financials), require **Vercel Deployment Protection** or **Cloudflare Access**.

## 7. Regulated and bilingual pages

- Keep required disclaimers, attorney-advertising notices, and license numbers visible in 13px text. Never cut them as clutter.
- Zero unverifiable claims: no 'best', 'guaranteed', or outcome numbers unless supplied with a verifiable source shown on the page.
- Bilingual pages must carry identical numbers, deadlines, disclosures, and ask, written natively in each language.
- End every regulated deliverable with a compliance-review flag.

## 8. Artifact slop reference & pre-ship check

### Visual, layout, and regulated artifacts (`UI`)

- **UI-01 Prose walls where visuals belong** (strong): Shipping paragraphs and bullet lists where a number tile, bar chart, timeline, or comparison card carries the message. Bad: `Three paragraphs describing October revenue, visitor, and signup changes.` → Better: `Three KPI tiles with delta pills and one customer waterfall chart.`
- **UI-02 Missing context header or buried ask** (strong): Missing the short <=15-word header line (what, from whom, to whom, date) or missing a clear single ask. Bad: `Welcome back, Team! Your AI-powered growth command center.` → Better: `Growth report · October 2026 · From Alex to Northwind · Reply by Friday`
- **UI-03 Wrong form for the reader's job** (strong): Using one generic skeleton of tiles and tabs for every job instead of matching the 7 forms (decision, report, dashboard, guide, slides, tool, cheat sheet). Bad: `A proposal to a boss built as a 6-tile dashboard with tabs.` → Better: `A decision page: ask and deadline on top, options side by side, recommended option marked.`
- **UI-04 First-screen word budget violated** (medium): First screen outside the 50–120 word window (under 50 hides the reasons; over 120 becomes a wall of text). Bad: `A 300-word executive summary before the first number.` → Better: `Header line, title, ask, and 3–4 tiles or 1 visual totaling 50–120 words.`
- **UI-05 More than 4 top numbers or repeated numbers** (medium): Over 4 KPI tiles competing at the top, or repeating the same number in the title, a tile, and a table. Bad: `Six sparkline cards all shouting at the top of the page.` → Better: `At most 4 top KPIs, each with a comparison baseline ('+1.2% vs September').`
- **UI-06 Decoration posing as a visual** (strong): Mock app windows, bars without numbers, icons replacing data, or buttons that do nothing. Bad: `Sparkline SVGs with no axis labels, values, or comparison baseline.` → Better: `Every visual carries readable numbers, units, and axis labels.`
- **UI-07 More than 4 sections** (strong): Exceeding 4 sections under the first screen, turning a crisp page into a long-scroll dossier. Bad: `Eight stacked sections with tabs hiding extra walls of text.` → Better: `Cut to at most 4 sections that support this week's action.`
- **UI-08 Cards or lists with more than 5 items** (medium): Overloading a card or list with 6+ items instead of keeping what the reader acts on. Bad: `A 12-row activity feed card.` → Better: `At most 5 items per card or list.`
- **UI-09 More than 1 table or duplicate list** (medium): Showing 2+ tables on a page, or showing the same items as both cards and a table. Bad: `Three comparison tables plus a calendar of the same items.` → Better: `At most 1 table per page; pick the single view that answers the question.`
- **UI-10 Grid with more than 6 columns** (medium): A CSS grid with >6 columns that breaks or crushes text on narrow viewports. Bad: `grid-template-columns: repeat(10, 1fr);` → Better: `Use <= 6 columns or a wrapping timeline/list.`
- **UI-11 Font size outside the 5-size kit** (strong): Using arbitrary px font sizes instead of the restrained 5-size scale: 40, 32, 22, 16, and 13px. Bad: `font-size: 44px; font-size: 15px; font-size: 11px;` → Better: `Use only 40px (big numbers), 32px (h1), 22px (h2), 16px (body), 13px (labels/disclosures).`
- **UI-12 Emoji in UI instead of SVG line icons** (strong): Using emoji characters (🚀, 💰, 👋, ✨) as UI icons or badges in HTML artifacts. Bad: `<h1>Welcome back, Team! 👋</h1>` → Better: `Use clean 1-color SVG line icons or plain text.`
- **UI-13 white-space: nowrap overflow hazard** (strong): Forcing nowrap inside boxes that can overflow on 400px mobile screens. Bad: `.pill { white-space: nowrap; }` → Better: `Let boxes and pills wrap or grow with their content.`
- **UI-14 CSS gradients** (strong): Using linear-gradient or radial-gradient backgrounds or text clips. Bad: `background: linear-gradient(90deg, #8b5cf6, #3b82f6);` → Better: `Use solid surface tokens and one restrained accent color.`
- **UI-15 Missing required disclosure on regulated page** (strong): Legal, medical, or advertising page missing a visible 13px disclosure, disclaimer, or license notice. Bad: `A personal injury landing page with no attorney-advertising disclaimer.` → Better: `Keep the required disclosure visible in 13px text at the bottom of the page.`
- **UI-16 Unverifiable claims or superlatives** (strong): Using 'best', 'guaranteed', '#1', or unsourced outcome numbers on client-facing pages. Bad: `The best lawyers with a 100% guaranteed win rate.` → Better: `Cite only user-supplied, sourced numbers and avoid guarantees.`

Read the page as a zero-context reader before shipping:
1. Hide paragraphs: do visuals alone tell the story?
2. First screen: 50–120 words, point + reasons + ask clear, no empty band?
3. Every visual shows readable numbers/labels; every delta names its baseline?
4. Cut half the words, each number appears once, totals add up?
5. Zero notes under numbers, headings, or card titles?
6. At most 4 sections, 5 items per card, 1 table, no duplicate lists?
7. No overflow or mid-number wrap at `1440px` and `400px`?
8. Top header says what/from/to/date; ask stands out once?
9. Every heading is a normal sentence; every needed detail is present?
10. Could the reader forward it to their boss without explaining anything?

Run `humancut lint <file.html>` (or `humancut lint --profile regulated <file.html>`) and confirm exit code `0`.
