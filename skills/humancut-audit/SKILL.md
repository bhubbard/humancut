---
name: humancut-audit
description: |
  Audit prose, social posts, replies, and regulated copy for AI slop without rewriting unless asked.
  Use when checking a draft, LinkedIn/X post, or thread reply against the 86-pattern catalog.
license: MIT
metadata:
  version: "1.1.0"
---

# Humancut Audit: non-destructive slop detector

Check a draft against the 86-pattern `humancut` catalog and report every real tell with its ID, exact text, and a brief fix.

## Rules

1. **Run `humancut lint` or `humancut score` first when available.** Use `humancut lint --profile <prose|social|reply|regulated> <file>` for instant mechanical hits, or `humancut score <before> <after>` to report transparent recommended-change counts before and after an edit.
2. **Do not rewrite unless asked.** Report findings cleanly so the writer stays in control.
3. **Do not invent a fake AI percentage.** Never guess whether an AI or human wrote the draft. (The `0–100` `humancut score` measures deterministic pattern hygiene, never AI probability.)
4. **Weight by strength.** One **strong** tell (`ST-01`–`ST-05`, `CH-01`–`CH-04`, `SO-01`–`SO-03`) is worth flagging. Treat an isolated **weak** word (`VO-01`–`VO-02`, `RY-03`) as minor; flag clusters where multiple weak tells appear in the same paragraph.
5. **Respect quotes, code, and voice.** Ignore watched phrases inside code blocks, URLs, blockquotes, or titles.

## Output format

For each finding, return one concise line:

`[ID] Pattern Name (strength) — "exact quoted text" — Fix: brief concrete rewrite`

Group findings by **Strong (fix first)** and **Medium / Cluster (tighten)**. If the draft is clean, say so in one line.

## Audit-specific patterns (Social, Imagery, Substance)

### Inflation, vagueness, and borrowed authority (`IN`)

- **IN-01 Inflated significance** (strong): Claiming an ordinary detail 'marks a pivotal moment', 'sets the stage for', or leaves an 'indelible mark'. Bad: `Founded in 1989, the institute marked a pivotal moment in regional statistics.` → Better: `The institute was founded in 1989 to decentralize regional statistics.`
- **IN-02 Vague connection or association** (medium): Saying two things are 'associated with' or 'in connection with' instead of naming the actual relationship. Bad: `He was associated with the leadership of the orchestra.` → Better: `He founded and conducts the orchestra.`
- **IN-03 Shallow -ing phrases** (medium): Bolting a participle clause onto a plain fact to manufacture depth ('symbolizing...', 'underscoring...', 'reflecting...'). Bad: `The logo uses blue and gold, symbolizing trust and reflecting a deep commitment to quality.` → Better: `The logo uses blue and gold.`
- **IN-04 Sales and travel-brochure language** (strong): Promotional adjectives where neutral description belongs: nestled, breathtaking, stunning, must-visit, commitment to excellence, groundbreaking. Bad: `Nestled within the breathtaking region of Gonder, the town stands with rich heritage.` → Better: `Alamata Raya Kobo is a town in the Gonder region of Ethiopia.`
- **IN-05 Borrowed authority and vague attribution** (strong): Citing unnamed experts ('Experts argue', 'Studies show', 'Widely regarded') or stacking prestige outlet names without a real citation. Bad: `Studies show posting daily works, and experts agree consistency is key.` → Better: `Name the actual study and sample size, or cut the claim.`
- **IN-06 Generic claims and portability test failure** (medium): Sentences so generic they could be pasted unchanged onto any competitor's homepage ('committed to delivering value'). Bad: `We're committed to delivering value and empowering teams to succeed.` → Better: `We cut month-end reconciliation from three days to two hours.`
- **IN-07 Smoothing the specific or inventing examples** (strong): Replacing a sharp fact with vague praise ('a leading expert') or inventing a fictional persona ('Sarah, a marketing manager, saved 10 hours'). Bad: `Sarah, a busy marketing manager, saved 10 hours a week using our tool.` → Better: `Use a real named customer with permission, or state the measured feature timing.`
- **IN-08 Telling instead of showing** (medium): Labeling a result 'surprisingly', 'interestingly', or 'importantly' instead of showing the numbers. Bad: `Surprisingly, the simpler checkout flow won.` → Better: `The one-page checkout converted 2.1x higher than the three-step flow.`
- **IN-09 Superficial balance and hollow advice** (medium): Empty 'both sides' filler ('Both approaches have pros and cons') or imperatives with no steps ('Just focus on quality'). Bad: `Both approaches have advantages and disadvantages depending on your needs.` → Better: `Use SQLite under 100 writes/sec; switch to Postgres when you need concurrent writers.`
- **IN-10 Hollow promises** (medium): Clickbait completeness claims ('Everything you need to know', 'the ultimate guide', 'master X in minutes'). Bad: `Everything you need to know to master Rust in 10 minutes.` → Better: `How to parse JSON with serde in Rust.`

### Imagery and cliché metaphors (`IM`)

- **IM-01 Cute metaphors and personification** (medium): Abstract software or data performing human actions ('Your data is whispering insights', 'Analytics finally get honest'). Bad: `Your dashboard is finally telling the truth about churn.` → Better: `The churn report now excludes paused trial accounts.`
- **IM-02 Things that live or sit** (weak): Using 'lives' or 'sits' for stored files, configs, or data ('where your customer data lives'). Bad: `This is where your configuration lives.` → Better: `Configuration is stored in config.toml.`
- **IM-03 Mixed, fuel, and secret-sauce metaphors** (medium): Overused startup clichés: north star, fuel the engine, flywheel, rocket ship, catalyst, silver bullet, secret sauce, holy grail. Bad: `Consistency is the secret sauce that fuels your growth flywheel.` → Better: `Accounts that posted weekly grew twice as fast.`

### Social media and LinkedIn slop (`SO`)

- **SO-01 Broetry and hook formulas** (strong): Single-sentence line breaks down the page paired with clickbait hooks ('Unpopular opinion:', 'Stop doing X.', 'Nobody talks about this:'). Bad: `Unpopular opinion:\n\nMost founders fail.\n\nHere's why 👇` → Better: `Most founders in our cohort stalled because they waited six months to talk to users.`
- **SO-02 Thrilled to announce and humblebrag setups** (strong): Performative announcements ('I'm thrilled/humbled to announce') or disguised bragging ('I still can't believe...'). Bad: `I'm thrilled and humbled to announce that I'm joining Acme!` → Better: `I joined Acme this week as staff engineer on the storage team.`
- **SO-03 Engagement bait closers** (strong): Forced conversation starters ('Agree?', 'Thoughts?', 'That's it. That's the post.', 'P.S. Repost this'). Bad: `Culture eats strategy for breakfast. Agree? Thoughts below 👇` → Better: `End on the concrete point.`
- **SO-04 Hashtag walls** (medium): Piling 4 or more hashtags at the end of a post (#AI #Leadership #Innovation #Growth). Bad: `#AI #Leadership #Startup #Growth #FutureOfWork` → Better: `Use zero hashtags, or at most one or two where the platform requires them.`
- **SO-05 Fake vulnerability arc and lesson lists** (medium): Formulaic 'I failed, hit rock bottom, then learned 5 lessons' posts and '10 things X taught me' threads. Bad: `I got rejected 47 times. Here are 7 lessons that changed my life:` → Better: `Share the one specific mistake and what you changed.`
- **SO-06 Thread markers on standalone posts** (medium): Using 🧵, '1/', or 'A thread' on a standalone post. Bad: `How we cut p99 latency in half. A thread 🧵 1/` → Better: `State the result directly in the post.`
- **SO-07 P.S. engagement bait** (medium): Appending 'P.S. Repost/Follow/Share if this helped' to every post. Bad: `P.S. Repost this to help another founder.` → Better: `End on the last real point.`
- **SO-08 Comment slop** (strong): Generic AI-generated reply praise ('Great insights!', 'Thanks for sharing, this is gold.'). Bad: `Great insights! Thanks for sharing, this is gold.` → Better: `Mention the specific point you agree or disagree with.`
- **SO-09 Contrarian template** (medium): Formulaic contrarian opener ('Everyone says X. They're wrong.'). Bad: `Everyone says cold email is dead. They're wrong.` → Better: `Our outbound reply rate rose from 3% to 9% after shortening emails to 40 words.`

### Visual, layout, and regulated artifacts (`UI`)

- **UI-15 Missing required disclosure on regulated page** (strong): Legal, medical, or advertising page missing a visible 13px disclosure, disclaimer, or license notice. Bad: `A personal injury landing page with no attorney-advertising disclaimer.` → Better: `Keep the required disclosure visible in 13px text at the bottom of the page.`
- **UI-16 Unverifiable claims or superlatives** (strong): Using 'best', 'guaranteed', '#1', or unsourced outcome numbers on client-facing pages. Bad: `The best lawyers with a 100% guaranteed win rate.` → Better: `Cite only user-supplied, sourced numbers and avoid guarantees.`

For the complete 86-pattern catalog, see `references/patterns.md`.
