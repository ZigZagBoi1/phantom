//! The style catalog: the 38 styles, the story formats, the per-scene AI field help and the
//! general writing playbook. Ported from the original app's v1.5.1 style list, format list and
//! scene ("preset") definitions; generated from the deobfuscated sources, then rebranded.
//!
//! A style is a way of making a video: it names the scene that renders it, the field presets it
//! implies and the writing rules an AI follows to fill that scene's fields.

/// One video style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleDef {
    /// Stable id (`main`, `reddit`, ...).
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Short label (what users type: "run the vote style").
    pub label: &'static str,
    /// What the style is, for people.
    pub about: &'static str,
    /// Platforms it does best on.
    pub best_on: &'static str,
    /// Preview thumbnail id.
    pub preview: &'static str,
    /// The scene id that renders it (one of `SCENES`).
    pub scene: &'static str,
    /// The format (see [`FormatDef`]) to start from, if any.
    pub format: Option<&'static str>,
    /// The writing rules for an AI making a video in this style.
    pub rules: &'static str,
    /// Field presets the style implies, as (key, value) on the scene's fields.
    pub defaults: &'static [(&'static str, &'static str)],
}

/// A proven structure for one scene: what to put in which beat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatDef {
    pub id: &'static str,
    /// The scene id that renders it.
    pub scene: &'static str,
    pub name: &'static str,
    pub rules: &'static str,
}

/// Every scene id a style or format can name.
pub const SCENES: &[&str] = &["story", "list", "post", "stats", "versus", "terminal", "clip", "narrated", "meme", "stickman", "blox", "slides", "duo", "morph", "lecture", "space", "cutaway", "diorama", "ps2", "ink", "pixel", "hose", "tv"];

static STYLES: &[StyleDef] = &[
    StyleDef {
        id: r#"diorama"#,
        name: r#"3D diorama"#,
        label: r#"diorama"#,
        about: r#"A little 3D world on a floating block of ground, any scene (a yard, a city block, a farm, a desert, the moon...): each line adds pieces that stay, takes some away or makes something happen (a storm, a fire, a flood, years passing), with a tag on what changed and a number climbing in the corner."#,
        best_on: r#"Shorts, TikTok, Reels"#,
        preview: r#"dio-grow"#,
        scene: r#"diorama"#,
        format: Some(r#"dio-grow"#),
        rules: r#"create_reel format dio-grow, dio-time, dio-disaster or dio-versus (preset diorama), 25-45 s, narrated. Pick the scene base (set) that fits the story: yard, park, farm, city, desert, beach, snow, forest, moon, studio (a clean stand for one object). Each line adds pieces that stay, takes some away (-car, -all) or makes something happen (mow, rain, snow, storm, fire, flood, drain, grow, clear, night, day, launch, quake, tornado, meteor, erupt, tsunami), so the little world changes every line. Buildings go up floor by floor, cars drive in, people wander; money is a pile that follows the counter; text=... puts words on signs, billboards and shop fronts; Blocks two puts two blocks one over the other (block=1 / block=2 lines) for before / after and us / them. Angles that suit it: how something grows (a company from a garage to a tower, a farm, a town, a launch site), what years do to a place (age=10, 100, 1000, 10000 with a YEAR counter and a title for each jump), what something costs as it fills up (counter total with real prices), weather and disasters, and what is under the ground (basement, bunker, tunnel, well... cut the front open). Use the tag (label) for the newest piece and a title with nothing new ("100 YEARS LATER"); cam=close on the piece the line is about (or on=<piece>), cam=low for something tall, cam=orbit for the big reveal, cam=wide to end. Every fact, price, date and number is real and from a source you checked that day; a made-up "you" story says so by being told to "you" and claims no records; time-passing stories say "could" and follow real estimates. Never draw or name a real company's logo or building as theirs, never a real person's likeness. The user's product (if they set one) almost never fits; leave the logo, end card and disclaimer off (cta_seconds 0, disclaimer empty) unless the reel is about one. Our own drawing and words: never another channel's intro or captions copied line for line. Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new scene, a new opening line and new pieces each time, never the same first line twice, and keep mixing in the account's other styles. Narrated ones use a realistic AI voice: turn on TikTok's AI-generated label and Meta's AI info label when posting them. Post caption: the hook, a question, 3-5 hashtags."#,
        defaults: &[(r#"cta_seconds"#, r#"0"#), (r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"screen"#,
        name: r#"Screen tutorial"#,
        label: r#"screen"#,
        about: r#"A real screen recording of the app doing the thing, with a voice walking through the steps and callouts on screen. The proof is the screen."#,
        best_on: r#"TikTok, Shorts"#,
        preview: r#"story-screen"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Use the product's bundled recording (the user's brand profile lists it) or record a fresh one of the app on this PC, look at the frames, set fields.video to the recording, then story beats: a hook beat with the result, screen beats for each step (a = the second in the recording, "@x,y x2" to zoom on the button, b = the callout like "Click Scan"), and a follow beat. Only real recordings of real results on this PC; never fake or edit numbers. Trading tools only in paper / demo mode, with "Demo data" in the kicker, and never show demo PnL as earnings. Not financial advice on those."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"main"#,
        name: r#"Brand stories"#,
        label: r#"main"#,
        about: r#"Real stories in beats with live charts and numbers, and your product where it fits. The main style: everything else in the AI's instructions describes it."#,
        best_on: r#"Every platform"#,
        preview: r#"story-flat"#,
        scene: r#"story"#,
        format: None,
        rules: r#"The user's own reels (their brand, if they set one): the story formats, told by the writing playbook (hooks, the art style test and the voice test in WRITING_PLAYBOOK). Real stories in beats with live charts and numbers; the product appears only where the story naturally needs it, never as the hook."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"clipping"#,
        name: r#"Stream clips"#,
        label: r#"clipping"#,
        about: r#"The best moments from the Twitch and Kick streamers you pick: their top clips of the last day or week, cut vertical with the facecam on top, the gameplay below and captions on every line."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"clip-split"#,
        scene: r#"clip"#,
        format: None,
        rules: r#"Reels cut from the Twitch / Kick clips of the streamers set for this account on the Styles page (the user picks the streamers and last day or last week there). find_clips lists their top clips by views and marks the ones already used. When the user gives a YouTube video (in chat or in the reel queue), clip that instead: find_clips with video lists its most replayed parts; save_clip with the video address, start and seconds records the part. Same rules from here on, with the YouTube channel named in the post caption ("Clip: <channel> on YouTube"). Take the most-viewed clip that is not used yet and has a moment worth watching in 8-60s. save_clip it: it downloads the clip, captions the speech on this computer and returns frames. Look at the frames for the streamer's webcam. create_reel with preset clip: video = the saved file, source = the clip address, fit split, cam = the webcam area as "x,y,w,h" fractions of the frame (empty when there is no webcam), game = the gameplay area (empty = the middle of the frame; keep the webcam out of it when you can), sound on, zoom off, start and seconds on the best 8-45s (start on the action, cut dead air), headline = a short hook from what happens or what is said (never promise what the clip does not show), captions = save_clip's caption lines for that span (leave captions empty when the frames show the stream's own captions already burned into the video: two sets of captions look broken; or set game to leave them out), disclaimer empty (it is not a trading reel). preview_reel to check the webcam sits right before render_reel. The cover is what gets the tap, so it is the streamer's face, big, in the middle of the reaction, with 2-4 clickbait words: render_cover (it makes a face cover for clip reels by itself: the face from the webcam area at the clip's loudest moment, and it shows the other moments to choose from). The words name the moment and leave the ending open ("HE *LOST* IT ALL", "CHAT DID *WHAT*", "*BANNED* LIVE?"), one word starred; they must be true to what the clip shows, never the headline word for word, never the streamer's name alone. Look at the result: a blank face, a blink or no face means another t (or focus around the person). It is only the clip: no end card, no logo, no brand, product, link or call to action on the video or in the post caption (create_reel leaves the end card off for clip reels). Add them only when the user asked for it. Name the streamer in the post caption ("Clip: <name> on Kick" or "on Twitch", with their @ on a platform where you know it). Never post as if you were the streamer or speak for them. Skip clips with nudity, slurs, violence or anything the platform would strike. Casino and gambling clips get limited or removed on TikTok, Instagram and YouTube: skip them unless the user said to post them, and never add a casino link or code."#,
        defaults: &[(r#"fit"#, r#"split"#), (r#"sound"#, r#"true"#), (r#"zoom"#, r#"false"#), (r#"disclaimer"#, r#""#), (r#"cta_seconds"#, r#"0"#)],
    },
    StyleDef {
        id: r#"reddit"#,
        name: r#"Reddit story"#,
        label: r#"reddit"#,
        about: r#"A Reddit-style post card, then the story read out over moving background footage with big captions popping in a few words at a time. Long stories come in parts, and the parts are what bring people back and make them follow."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"narrated-reddit"#,
        scene: r#"narrated"#,
        format: Some(r#"reddit-story"#),
        rules: r#"create_reel preset narrated (or format reddit-story). The first line is the post card: visual post, text = the post title (the hook: a moral dilemma or a shocking detail in the first words, the way the title of a top post reads), a = "r/<community> · u/<made-up name> · <hours>h", b = votes;comments (believable for that community, e.g. "14.2K;1,983"). Then the story, one or two sentences per line (visual none): first person, specific details (ages, places, exact words people said), building to a twist, ending on the question to the viewer ("So, am I the jerk?", "What would you have done?") so people argue in the comments. Write original stories in the voice of the community (AmItheAsshole, tifu, pettyrevenge, MaliciousCompliance, ProRevenge, relationship_advice, entitledparents, nosleep for scary ones) and keep them believable. Made-up usernames only: never a real person's username, name or face, never a real business accused of something. When the user gives a Reddit post (a link in chat or in the queue), read it with WebFetch, retell it in your own words with its facts, and credit it in the post caption ("Story: r/<community>"); if it can't be read, ask them to paste it, or write an original one and say so. Length 40-75 s. A longer story is split: part "Part 1", "Part 2"... on the card and the corner, each part ends on a cliffhanger line ("Part 2 is on my page."), the caption says the part; the next part (list_posts with the title as the query finds the last one) starts with a one-line recap on the post card line. Background: rotate the built-in ones (bg runner, bounce, slice) so reels in a row differ, or a video: list_media kind backgrounds lists the user's own (gameplay, parkour, soap cutting); set bg video, video = its path, bg_start somewhere random in it. A YouTube video the user gave for backgrounds: save_clip a part of it (up to 90 s; it loops) and use that file. Prefer footage without its own captions or big watermarks. Old public-domain films work too (find_archive kind film, then save_archive: it lands in the Footage folder; its credit line goes in the post caption). Voice: the user's voice, read fast (gap 0.1-0.15). captions words, caption_color yellow or green. Music: none, or creepy (bed_volume 0.25) for scary ones. Effects only on the twist line (zoom boom, or scratch), never on every line. Follow the account's tone (its account line; Styles page): clean = nothing a parent would mind, no swearing ("jerk", not "a-hole"); edgy = dark humour and mild swearing, strong words censored on screen and in the voice line ("f*ck" on screen, "freaking" read out); raw = swearing allowed, written and said as people say it. In every tone: no slurs, no sexual content, nothing about minors and sex or self-harm, no real violence shown, nothing that targets a real private person; those get accounts struck. It is not a brand reel: no product, logo, end card, link or disclaimer on the video or in the caption (the preset leaves them off), unless the user asked for them. The account's niche is the topic when there is one. Post caption: the title as a question or teaser, "Part N" when it is a series, 3-5 hashtags like #redditstories #aita #storytime."#,
        defaults: &[(r#"bg"#, r#"runner"#), (r#"captions"#, r#"words"#)],
    },
    StyleDef {
        id: r#"ink"#,
        name: r#"Ink cartoon"#,
        label: r#"ink"#,
        about: r#"A true, strange story told fast by a narrator while our own caricature cast acts out every line, drawn like hand-inked cartoon cels: thin warm-brown pen lines, flat colours, big lumpy heads, plaid and stubble, a camera that never stops moving and a warm grainy print look."#,
        best_on: r#"Shorts, Reels, TikTok"#,
        preview: r#"ink-story"#,
        scene: r#"ink"#,
        format: Some(r#"ink-story"#),
        rules: r#"create_reel format ink-story (preset ink), 30-60 s (90 at most), narrated at about 3.5 words a second with almost no pauses (gap 0.05). Open in the middle of the worst or strangest moment, present tense, one line; then who it is, what they wanted, the turn, the twist, one closing line. Short sentences. Titles like "He [did X] for [Y]" or "How [someone] [outcome]". Every line is a shot: who it is about (who=), a move that acts it out (shock, anger, smug, grief, joy, dig, hold, phone, point...), a new move every line, and a prop for every thing the line names (drive, cash, coin, letter, phone, gavel...): never leave a noun as just a word. Change places with set= (it whip-pans), use solo on lines about one person, a top label for a time jump ("2013", "3 YEARS LATER"). Leave the shots to the hub (it cycles close, wide, insert and reaction and never holds one framing twice); shot=close on the closing line. True stories only, and every fact checked from a source (dates, amounts, what a court or company did); say "reportedly" or leave out what is not confirmed. The people in it are drawn as our own cast, never named or drawn as a real person's likeness; never the source creator's characters or words. Cast: pick builds that differ (one huge, one thin, one short) from our own cast (bubba, vince, dot, rico, gramps, lulu, tex, kev), and give a new story a new cast and places where it can. Colours: one palette per video (sunset, neon or rust). Money and crypto stories are fine as stories (a lost drive, a scam, a famous mistake), told straight: no profit claims, no "you could have made", no price calls, and "Not financial advice." on the end. The user's product (if they set one) comes in only where the story makes it the lesson, never as the hook. Voice: one voice reads the whole story (one voice per reel), the user's default voice. Every video different: a new story and a new first line each time, and keep mixing in the account's other styles."#,
        defaults: &[(r#"cta_seconds"#, r#"0"#)],
    },
    StyleDef {
        id: r#"stickman"#,
        name: r#"Stickman"#,
        label: r#"stickman"#,
        about: r#"A hand-drawn stick figure acts it out: narrated "why does your PC..." explainers, or wordless "this guy vs that guy" clips where the smart move lights up. The stickman shows the problem, a real screen recording shows the fix."#,
        best_on: r#"Shorts, TikTok, Reels"#,
        preview: r#"stick-versus"#,
        scene: r#"stickman"#,
        format: Some(r#"stick-explainer"#),
        rules: r#"create_reel preset stickman, alternating two formats. stick-versus (10-25 s, wordless): two figures named in labels ("Default Windows guy;Tweaked guy", "Overthinker;Doer"), the same situation for both, every beat "poseA/poseB", voiceover off, captions title with one short setup line per beat (*word* in the highlight colour), the payoff beat with win=a or win=b and a big word, the product (if any) for 2-3 s as a laptop or screen prop showing its real recording; bed phonk or lofi, sfx on, loop on; the post caption ends "Which one are you?". stick-explainer (45-65 s, narrated): a "Why..." / "How..." question the viewer can't answer in the first line, one or two sentences a beat and a new pose or prop every beat (a scene every 2-4 s), cam=close on the reveal, the fix on a real screen (a screen or laptop prop with the product's bundled recording from the brand profile or a record_screen one; look at every frame for private data first), captions words, the user's voice, bed lofi low. Frame the topic as a rivalry, a mystery or a mini-story, never a definition: "stickman explains RAM" style videos get a few hundred views. The stickman shows the problem; the real screen shows the fix. Make it look made, not empty: put the story in places (set=bedroom, office, street, door, kitchen, store, park, camp...), a new place every 1-3 lines, with weather when it fits (weather=night, rain, storm, snow), the figure walking in (enter=left) on a new place, and held things (torch, bottle, bag, key, money). figure cartoon (the default) is the polished look; captions box suits relatable skits. Places render as real 3D sets the flat figures stand in (world 3d, the default: the 2.5D look of the biggest stickman story channels), with the camera always gliding, so keep the frame busy too: every line gets an action the figure does on that word and a new framing (cam=close, cam=a/b, push) every line or two; every noun said gets something on screen (a prop, a place, a big word); and in about a quarter of the scenes a second or third figure reacts ("talk/laugh/shock" with labels for three). Narration with almost no pauses reads best (gap 0.08, the default). Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new script with a real point, different poses, props, camera and hook each time, never the same opening twice. Keep one figure per series (gear, look and highlight colour), change them between series, and keep mixing in the account's other styles. Scenes and characters are made up; every fact, setting, menu path and tool feature is real (the user's brand profile for their products). Numbers only as the recording shows them. Trading and prediction-market tools: the figure hands the work to a robot prop ("AI trades for you, easy"), never the bot's screens, never a chart going up, P&L, wins, profit or "bet"; a plain risk line on screen or in the voice ("It can lose too.") and disclaimer "Not financial advice.". Our own figure only: never a look-alike of an existing stick-figure character (Alan Becker's coloured figures or the animator-fights-the-drawing idea, Henry Stickmin's bean head and hat), no meme characters, no real people. Narrated ones use a realistic AI voice: turn on TikTok's AI-generated label and Meta's AI info label when posting them. Post caption: the hook as a question, the series name when it is one ("Windows crimes #4"), the tool named once, 3-5 hashtags."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"ask"#,
        name: r#"Ask the AI"#,
        label: r#"ask"#,
        about: r#"A person asks, your AI character answers: two 3D characters at a desk, a claim everyone repeats, checked in three named parts on a board above them. Reads like an episode of a show, and every episode ends on "send this to the friend who..."."#,
        best_on: r#"Reels, TikTok, Shorts"#,
        preview: r#"ask-explainer"#,
        scene: r#"duo"#,
        format: Some(r#"ask-explainer"#),
        rules: r#"create_reel format ask-explainer (preset duo), 45-70 s. The cold open, full screen, under 6 seconds: the AI character says a claim or a number people in the niche already repeat (a chip line puts it in the corner), the asker's bubble asks what the viewer is thinking ("is that true?", "wait, which one?"), the AI promises the parts ("Let me show you. Three parts."). Then the board: part=1, part=2, part=3, each named in the parts field, 3-5 short lines a part and a new diagram every line or two (steps, number, bars, stamp, card, a screen line with the real recording). The last part is the honest check ("Is it real?", "Does it matter?", "What it costs") and lands on a stamp. The last line is the end card. Two voices, in this style only: the AI character has the reel's voice and the asker the user's other voice, which the hub puts in asker_voice by itself (leave both voice fields alone). Then the asker's lines are heard and the asker may open the reel with the claim ("people say X. is that true?"); with no second voice their lines are bubbles. The asker is the viewer. Every 8-12 seconds a bubble with the doubt a real person would have ("so it's free?", "and if it breaks?", "so am I rich?"): 2-6 lowercase words, never a setup for the product. The AI answers it straight, also when the answer is no ("No. But..."). Topic: something people already argue about or want right now (a launch, a setting, a claim going round, a way to save time or money), answered with checked facts; a tool is the "how" in the middle part, shown with its real recording (from the brand profile), never the hook. One idea a reel. Lines of 3-9 words, written to be heard; numbers only with a source. Every reel different: a new claim, new part names, a different room, sign, board title and diagrams. Keep the two characters and their colours the same within a series so the account is recognisable, and keep mixing in the account's other styles. Trading and prediction-market tools: no "people make $X" claim as the hook, no chart going up, P&L, wins or profit on the board; "AI trades for you, easy" in words, the check part says plainly that it can lose, disclaimer "Not financial advice.". Our own two characters, rooms and words only: never another channel's characters, mascot, set or lines, and the AI character keeps its own name (char_name), never the name or look of a real AI product. The end card's next step is something the account really does: a keyword to comment ("Comment *TWEAK* for the steps") only when the steps are in the caption or the pinned comment and the run answers those comments (the per-thread limit applies); otherwise "Follow for *part two*" or the tool's link. Never promise a DM. Post caption: the hook as two short sentences, one line on what the reel shows, the same next step as the end card, "send this to the friend who...", 4-5 niche hashtags. It is narrated by an AI voice: turn on TikTok's AI-generated label and Meta's AI info label."#,
        defaults: &[(r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"hose"#,
        name: r#"Rubber hose"#,
        label: r#"hose"#,
        about: r#"A true, strange story told like a 1930s ink-and-paint cartoon: our own bouncing bean-bodied cast with hose arms and white gloves on old black-and-white film, irises between places and art-deco title cards."#,
        best_on: r#"Shorts, Reels, TikTok"#,
        preview: r#"hose-story"#,
        scene: r#"hose"#,
        format: Some(r#"hose-story"#),
        rules: r#"create_reel format hose-story (preset hose), 30-60 s, narrated at about 3.3 words a second (gap 0.05). Open on the strangest moment, present tense; then where and when, the trick or mistake, a title card for the turn, what happened, one closing line (shot=close end). Every line is acted: who it is about (who=), a new move every line (talk, point, shock, laugh, sneak, run, sad, anger, whistle, shrug, fall...), a prop for every thing the line names (cash, bag, letter, paper, phone, key, safe, clock, bomb, pie...), set= for a new place (it irises), solo for lines about one person, a top sign for dates, title for "THE NEXT DAY" or "MEANWHILE". True stories checked from a source; history, cons, blunders and odd inventions suit it best; say "reportedly" where accounts differ. The people are our own cast (bert, mabel, gus, skip, otto, pearl), never named or drawn as a real person, and never an old studio's characters (no mouse, cat, sailor or cup characters from real cartoons). Film: mono most of the time, sepia or twostrip for variety. Money and crypto stories told straight: no profit claims, no price calls, "Not financial advice." on the end; the user's product only where the story makes it the lesson, never as the hook. Voice: one voice reads it all (the user's default). Every video different: a new story and a new first line each time, and keep mixing in the account's other styles."#,
        defaults: &[(r#"cta_seconds"#, r#"0"#)],
    },
    StyleDef {
        id: r#"proof"#,
        name: r#"Before / after"#,
        label: r#"proof"#,
        about: r#"The problem, then the fix, on a real recording: the full drive, the stutter, the failed check first, then the same thing fixed, with the numbers slammed on screen. 10-20 seconds, no slides."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"clip-proof"#,
        scene: r#"clip"#,
        format: None,
        rules: r#"create_reel preset clip with a real recording of the tool on this PC: the app's bundled recording (the user's brand profile lists it) or record_screen a fresh one (launch: its Start menu name). Look at every frame before using it: no personal data, wallets, emails or names on screen. The recording shows the before and then the after of the same thing (free space before and after a cleanup, a failed check before and after the fix, a game without and then with the setting). fit cover (blur for a wide window), look meme, zoom off, seconds 10-20: open on the problem, cut to the fix fast. stamps on the two numbers the recording itself shows ("2.1 | 3.2 GB free / before", "9.4 | 41.8 GB free / after"); never a number that is not on screen. punches on the button that does it. headline: the problem in the viewer's own words, 3-8 words, no product name ("my PC after 2 years of games"). captions: 2-4 short lines, or none. A voice is optional; music or the recording's own sound. No end card or logo: the tool is named in a short last caption and in the post caption. Not for the trading tools. A wide app window: fit cover with game set to the panel that matters (moving with the action: "0 | x,y,w,h; 8 | x,y,w,h", fractions read off the frames), so its text reads on a phone; never the whole window shrunk to phone width."#,
        defaults: &[(r#"fit"#, r#"cover"#), (r#"look"#, r#"meme"#), (r#"zoom"#, r#"false"#)],
    },
    StyleDef {
        id: r#"versus"#,
        name: r#"Free vs paid"#,
        label: r#"versus"#,
        about: r#"A paid app people really buy, its price slammed on screen, then the user's free product doing the same job on a real screen. "Why are you paying for this?""#,
        best_on: r#"Shorts, TikTok, Reels"#,
        preview: r#"story-myth"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Only for a free product of the user's whose brand profile lists paid rivals, and only the rivals listed there; follow its rules for comparing. Check the rival's price on its own store page that day. Story reels, 15-30 s: a hook beat with the paid thing and its price in the viewer's words ("People pay $45 a year for this."; stamp the price, small line "list price, per year"), one beat on what that money buys, then screen beats of the free product doing the same thing for real (its bundled recording or a fresh screen recording; look at every frame for private data), a verdict stamp ("$0" or "FREE", small line: the real difference, e.g. "no account, no background service"), then a follow beat with the product's link. Or the clip scene: the same recording with the price stamp first and "$0" on the result. One rival per reel; a series across rivals works ("Paid vs free, part 2"). Never invent numbers: space freed, FPS or scores only as the recording shows them."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"top"#,
        name: r#"Voiced top 5"#,
        label: r#"top"#,
        about: r#"A countdown, one item per beat, every line voiced with sound effects and music. The talking version of a "top 5" list."#,
        best_on: r#"TikTok, Shorts"#,
        preview: r#"story-top"#,
        scene: r#"story"#,
        format: None,
        rules: r##"Story reels, never the silent list preset: a hook beat ("3 Windows shortcuts nobody uses"), then one beat per item counting down (title visual: a = "#3", b = the item; or steps / card for what it does), each line saying what it does in one sentence, then a follow beat. 3-5 items, all real and checked."##,
        defaults: &[],
    },
    StyleDef {
        id: r#"cutaway"#,
        name: r#"Backyard cutaway"#,
        label: r#"cutaway"#,
        about: r#"The ground under a house cut open like a cake in 3D: each line builds one thing (a pool, a basement, a bunker, a tunnel) and it stays, while a total of what it all costs climbs in the corner. People watch to see how far it goes."#,
        best_on: r#"Shorts, TikTok, Reels"#,
        preview: r#"cutaway-build"#,
        scene: r#"cutaway"#,
        format: Some(r#"cutaway-build"#),
        rules: r#"create_reel format cutaway-build (preset cutaway), 25-40 s, narrated, one build a line (pool, basement, well, pipe, cable, septic, tunnel, bunker, cave, tree, garden, water, house), each with a short tag and its real cost. A story with an escalation: "You just bought a house with a big backyard." then builds that get bigger and stranger, the biggest on its own line with cam=close, the last line a question ("Would you build this?", "Which one would you skip?"). Another angle: the price of one dream backyard, or how deep things really go (a well, a mine, a bunker), with depths as tags. Every cost and depth is real and from a source you checked that day (a cost guide like HomeGuide, Angi or Fixr, a builder's price list, a government page), in one currency, said as "about" when the source gives a range; the total only adds what was said. No invented records or "the deepest ever". The user's product (if they set one) almost never fits; leave the logo, end card and disclaimer off (cta_seconds 0, disclaimer empty) unless the reel is about one. Our own drawing and words: never another channel's intro, captions style copied line for line or music. Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new topic, a new opening line and new scenes each time, never the same first line twice, and keep mixing in the account's other styles. Narrated ones use a realistic AI voice: turn on TikTok's AI-generated label and Meta's AI info label when posting them. Post caption: the hook, "which one would you build?", 3-5 hashtags (#diy #home #backyard)."#,
        defaults: &[(r#"cta_seconds"#, r#"0"#), (r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"ps2"#,
        name: r#"PS2 cutscene"#,
        label: r#"ps2"#,
        about: r#"Our own low-poly 3D characters act out a relatable moment like a cutscene from an old console game: faceted faces, warm light, a hard cut to a new shot every line, blocky subtitles and a soft, slightly fuzzy picture."#,
        best_on: r#"Reels, TikTok, Shorts"#,
        preview: r#"ps2-skit"#,
        scene: r#"ps2"#,
        format: Some(r#"ps2-skit"#),
        rules: r#"create_reel format ps2-skit (preset ps2), 15-35 s, a short scene between two or three people from our own cast (the cast field: jay, brad, mia, gus, kai, zoe, max, ava): a conversation everyone has had, told in short lines, one line a row, who=a/b/c on each. A new move on every line (talk, cross, smirk, drink, shrug, facepalm, laugh, shock...), props that fit (cup, glass, phone). Leave the shots to the hub (it cuts like a cutscene: two-shot, close-up, over the shoulder) and add shot=close or push only on the line that lands. The punchline is the last line or the one before it; a time jump with a top label ("3 HOURS LATER", "2:14 AM") in a new set is a good tag. Subtitles say exactly what is said, and the funniest version is the shortest. Voice: off by default (music under console subtitles is the look). When the user wants it voiced, one voice reads every line (one voice per reel), so keep it to lines that still work in one voice, or leave it voice-off. Keep a cast and a set per series ("jay and brad" at the cafe) so people come back for the characters. A product or tool comes in only as part of the joke ("I closed one." after a cleanup run), by name in a line, never the hook and never a pitch; scenes and characters are made up, anything said about a real tool or setting is true (the user's brand profile for their products). Trading and prediction-market tools: never in a cutscene about money won, a chart or "bet"; at most "AI trades for you, easy" said once, a plain risk line ("It can lose too.") and disclaimer "Not financial advice.". Our own characters, sets and words only: never a real person, celebrity or creator, never a real game's characters, logo, map, menu or music, never another account's series name, catchphrase or captions line for line. No swearing or anything a brand would not post, whatever the account's tone. Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new situation and a new opening line each time, never the same first line twice, and keep mixing in the account's other styles. Post caption: the situation as a question ("who is this in your friend group?"), 3-5 hashtags (#relatable plus the niche)."#,
        defaults: &[(r#"voiceover"#, r#"false"#), (r#"captions"#, r#"subtitle"#), (r#"bed"#, r#"lofi"#), (r#"cta_seconds"#, r#"0"#)],
    },
    StyleDef {
        id: r#"blox"#,
        name: r#"Blocky avatars"#,
        label: r#"blox"#,
        about: r#"Blocky game avatars act it out, the way Roblox-style story, rant and skit shorts do: a narrated rant with a new move on every line, a wordless two-avatar skit with chat bubbles, or one avatar dancing under a line everyone relates to. Our own avatar, worlds and moves, drawn by the hub."#,
        best_on: r#"Shorts, TikTok, Reels"#,
        preview: r#"blox-rant"#,
        scene: r#"blox"#,
        format: Some(r#"blox-rant"#),
        rules: r#"create_reel preset blox, rotating three formats. blox-rant (25-45 s, narrated): one avatar, a complaint or a small story the viewer knows from their own life, told in first person; one or two short sentences a beat, a new move on every beat and a camera change every second or third (cam=close on the punchline, cam=low for the big moment, cam=far for the opener or a walk), one big word on the turn, captions words, the user's voice, bed goofy or lofi low. blox-skit (12-25 s, wordless): two avatars named in names ("Me;My PC", "Day 1 me;Day 30 me"), every beat "moveA/moveB", voiceover off, captions title with one short setup line, what they say as bubble props (2-6 lowercase words, the way people type in a game chat), a fall, shock or cheer as the punchline with one effect on it (boom, shake), bed goofy or phonk, loop on. blox-dance (7-12 s, wordless): one avatar on dance, groove and spin for the whole clip under one relatable line as the title caption ("me after fixing *one* bug"), a new camera on each beat (cam=far, orbit, cam=low, push), bed phonk; the loop is the point, and the post caption does the talking. The avatar is the channel. Keep one look (the avatar field), one name and one world per series so people recognise it, and change the world or the time of day between series. A product or tool is the thing the avatar ends up using: type at the desk, then a screen=second panel with its real recording (the brand profile names the product's bundled one, or record_screen; look at every frame for private data first). It is never the hook. Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new script with a real point, different moves, props, cameras and a different hook each time, never the same opening twice, and keep mixing in the account's other styles. Scenes and characters are made up; every fact, setting, menu path and tool feature said in them is real (the user's brand profile for their products). Numbers only with a source. Trading and prediction-market tools: the avatar hands the work to the robot prop ("AI trades for you, easy"), never the bot's screens, never a chart going up, P&L, wins, profit or "bet", no coin or trophy prop on those reels; a plain risk line on screen or in the voice ("It can lose too.") and disclaimer "Not financial advice.". Our own avatars and worlds only. Never the Roblox name or logo on the video or in a name tag, nothing that reads as made in or endorsed by Roblox, no copy of a known avatar, creator's character, face or catalog item, no real game's map or footage. Game hashtags (#roblox) only when the reel's topic really is that game. A lot of young people watch this look: keep it clean whatever the account's tone. No swearing, nothing sexual, no gore, no bullying, nothing that asks kids to buy, click or message. Narrated ones use a realistic AI voice: turn on TikTok's AI-generated label and Meta's AI info label when posting them. Post caption: the hook in other words or as a question, one line that invites a reply ("which one are you?"), 3-5 niche hashtags."#,
        defaults: &[(r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"meme"#,
        name: r#"Meme slideshow"#,
        label: r#"meme"#,
        about: r#"Three to seven relatable memes in a row, a hard cut and a sound on each, with music made by the hub. The kind of post people send to a friend."#,
        best_on: r#"TikTok, Reels, Shorts"#,
        preview: r#"meme-slides"#,
        scene: r#"meme"#,
        format: Some(r#"meme-slides"#),
        rules: r#"create_reel preset meme (or format meme-slides): 3-7 panels, 1.8-3 s each, one joke per panel, all about the same thing (the audience's life in the account's niche: gamers, traders, students, gym, office...). layout top (the white caption bar) for most; impact for classic templates; over for reaction clips. Pictures: list_media kind memes (with look) shows the user's meme folder (templates, reaction pictures, screenshots): pick ones whose picture fits the joke and use them as image panels. No picture fits: a char panel (the mascot acting it out: shock, laugh, think, facepalm...), a text panel (notes for the notes-app look), or a screen panel on a part of a saved clip. Never a photo of a private person, and never a real person's name on a joke about them. Captions written like real meme pages: lowercase, short, the setups people use ("me when", "nobody:", "pov:", "my brain at 3am:", "them: / me:"), about a feeling everyone has had. One punchline panel gets an effect (zoom boom, fry bass, or sad); the rest are clean. Music: bed goofy or phonk (sfx on), or the user's own music file. loop on. Voice off, unless a panel's joke is spoken. Follow the account's tone (its account line; Styles page): clean = nothing a parent would mind, no swearing ("jerk", not "a-hole"); edgy = dark humour and mild swearing, strong words censored on screen and in the voice line ("f*ck" on screen, "freaking" read out); raw = swearing allowed, written and said as people say it. In every tone: no slurs, no sexual content, nothing about minors and sex or self-harm, no real violence shown, nothing that targets a real private person; those get accounts struck. It is not a brand reel: no product, logo, end card, link or disclaimer on the video or in the caption (the preset leaves them off), unless the user asked for them. The account's niche is the topic when there is one. Posted as a video; where the account also runs the slides style, the same panels can go up as a photo post (render_slides, browser_attach_slides). Post caption: a short relatable line and 3-5 niche hashtags."#,
        defaults: &[(r#"layout"#, r#"top"#), (r#"bed"#, r#"goofy"#), (r#"loop"#, r#"true"#)],
    },
    StyleDef {
        id: r#"greentext"#,
        name: r#"Greentext"#,
        label: r#"greentext"#,
        about: r#"A ">be me" story building up line by line on an imageboard-style post, read out deadpan, with a hit on the punchline. Short, absurd and very rewatchable."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"narrated-green"#,
        scene: r#"narrated"#,
        format: Some(r#"greentext"#),
        rules: r#"create_reel preset narrated (or format greentext). Every line is visual green: its text is one to three greentext lines separated by " / ", each starting ">" (">be me / >24, works in IT"); they stack up on one board and the voice reads them without the ">". 8-16 lines, 20-45 s. Write it the way greentexts are written: ">be me" first, tiny deadpan lines, ">mfw" and ">tfw" for reactions, a setup that escalates and a twist or self-own in the last line. Original stories only, posted as Anonymous (board field): never present it as a real person's post. The punchline line gets the edit: zoom boom, scratch, or sad. board_look classic (pale board, green text) or dark. Background: rotate the built-in ones (bg runner, bounce, slice) so reels in a row differ, or a video: list_media kind backgrounds lists the user's own (gameplay, parkour, soap cutting); set bg video, video = its path, bg_start somewhere random in it. A YouTube video the user gave for backgrounds: save_clip a part of it (up to 90 s; it loops) and use that file. Prefer footage without its own captions or big watermarks. Old public-domain films work too (find_archive kind film, then save_archive: it lands in the Footage folder; its credit line goes in the post caption). Voice: the user's voice, deadpan and quick (gap 0.15). Music: none or goofy at a low level. Follow the account's tone (its account line; Styles page): clean = nothing a parent would mind, no swearing ("jerk", not "a-hole"); edgy = dark humour and mild swearing, strong words censored on screen and in the voice line ("f*ck" on screen, "freaking" read out); raw = swearing allowed, written and said as people say it. In every tone: no slurs, no sexual content, nothing about minors and sex or self-harm, no real violence shown, nothing that targets a real private person; those get accounts struck. It is not a brand reel: no product, logo, end card, link or disclaimer on the video or in the caption (the preset leaves them off), unless the user asked for them. The account's niche is the topic when there is one. Post caption: one short line, 3-5 hashtags like #greentext #storytime."#,
        defaults: &[(r#"bg"#, r#"bounce"#), (r#"gap"#, r#"0.15"#)],
    },
    StyleDef {
        id: r#"pov"#,
        name: r#"POV meme"#,
        label: r#"pov"#,
        about: r#"A 6-12 second screen clip with one meme line on top ("pov: you finally found what was eating your FPS"), no voice, cut to loop. The way meme pages post."#,
        best_on: r#"TikTok, Reels, Shorts"#,
        preview: r#"clip-pov"#,
        scene: r#"clip"#,
        format: None,
        rules: r#"create_reel preset clip with a real recording of the tool on this PC: the app's bundled recording (the user's brand profile lists it) or record_screen a fresh one (launch: its Start menu name). Look at every frame before using it: no personal data, wallets, emails or names on screen. fit cover, look meme, zoom on, seconds 6-12, on the best moment of the recording (the result landing). headline = one meme line, lowercase, in a "pov:", "me when", "nobody:" or "when the" form, under 12 words, about the viewer's life, not the product ("pov: you deleted 40gb you never downloaded"). No captions, at most one stamp, no voice. music: an upbeat bed, or the recording's own sound. Cut it so the last frame flows back into the first (a loop). The tool is named only in the post caption. Trading tools: lines like "pov: your ai placed a trade while you slept" on the paper-mode screen, never money or profit. A wide app window: fit cover with game set to the panel that matters (moving with the action: "0 | x,y,w,h; 8 | x,y,w,h", fractions read off the frames), so its text reads on a phone; never the whole window shrunk to phone width."#,
        defaults: &[(r#"fit"#, r#"cover"#), (r#"look"#, r#"meme"#), (r#"zoom"#, r#"true"#), (r#"captions"#, r#""#)],
    },
    StyleDef {
        id: r#"slides"#,
        name: r#"Slideshow"#,
        label: r#"slides"#,
        about: r#"A post people swipe through: a cover that makes them stop, then one idea a slide (a tip, a step, a setting, a screenshot), and a last slide worth saving. Goes up as pictures on Instagram, TikTok, Threads, Facebook and X; Pinterest gets it as a short video with music."#,
        best_on: r#"Instagram, TikTok, Threads, Facebook, X"#,
        preview: r#"slides-tips"#,
        scene: r#"slides"#,
        format: Some(r#"slides-tips"#),
        rules: r#"create_reel preset slides (or format slides-tips / slides-steps): 5-8 slides, 10 at most. Slide 1 is the cover and does the whole job of a hook: a number or a claim the viewer wants proven ("4 Windows settings to turn *off* today"), 3-9 words, one *word* in the highlight colour. Then one idea a slide: a headline of 2-6 words and at most two short lines under it, big enough to read on a phone without zooming. The last slide is the payoff: the thing to save or send, or an end slide with the link. Show, don't list: every second or third slide is an image slide (a real screenshot of the setting, the menu, the result; "@x,y x2" zooms onto the part that matters) or a screen slide (one frame of a recording: record_screen or the product's bundled one; look at it for private data first). Words-only slideshows read as filler. Vary look, font and align between posts so no two look stamped out. Photo slideshows (format slides-photo; the look most TikTok slideshows have): every slide a photo slide, a picture filling it with a few words written on it. Pictures: find_images searches Pinterest, save_images keeps the ones you pick (list_media kind images shows what is already saved). One look for the whole post (same mood, light and colours), upright pictures, none with words, logos, watermarks or a recognisable person. They are other people's pictures, so every slide is made ours: our own words on it plus at least one change (a crop after the path "@x,y,w,h", flip, warm / cool / bw, grain, dim), and never the same picture in two posts. Words in lowercase, 3-12 a slide, the way people type on TikTok; slide 1 is the hook; pos= keeps them off the busy part of the picture. Alternate photo slideshows with the designed ones. Study before writing: find_slideshows with "@creator" lists a creator's slideshows with their likes and saves, and with a post's link shows its slides (creators in the niche are found in the account's TikTok tab: search, Photos). Look at two or three that did well and take the shape that works (the hook's angle, how many slides, how many words, the look), then write ours from scratch: never a post's own sentences, never its slides. add_references keeps what you saw. Write the way people type: short, plain, no "unlock", "game-changer", "here's why", no emoji rows. Every fact, setting and menu path is real and checked (the user's brand profile for their products; never a feature it does not list). The product, if any, is one slide near the end, never the cover. Trading and prediction-market tools: "AI trades for you, easy" in words only, never the bot's screens, a chart going up, P&L, wins or profit; a plain risk line ("It can lose too.") and disclaimer "Not financial advice." (on every other slideshow the disclaimer field stays empty). Posting: preview_reel, then render_slides (shape portrait for Instagram, Threads, Facebook and X; vertical for TikTok) and look at every picture, then browser_attach_slides per platform and mark_posted with kind slides. X takes 4 pictures: more than that goes up there as the square video. Pinterest gets the video (render_reel; its music is made by the hub) or one slide as a 2:3 picture (render_image shape pin). TikTok only as a photo post: when its uploader takes only video on this account, leave TikTok out for that slideshow. YouTube never (both count a video of still slides as low-effort): post another style there. One slideshow counts as that platform's post for the run, with the same gap as a reel. Post caption: the cover line in other words, a reason to save or send it ("save this for your next reinstall"), 3-5 niche hashtags. Not every post: keep mixing in the account's video styles."#,
        defaults: &[(r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"whatif"#,
        name: r#"What if"#,
        label: r#"whatif"#,
        about: r#"One impossible question answered step by step with real numbers: "What if the Sun vanished?" in bright, flat space scenes with a little astronaut, or "What if you never slept?" as a stick-figure cartoon at dusk. People stay to hear how it ends."#,
        best_on: r#"Shorts, TikTok, Reels"#,
        preview: r#"whatif-space"#,
        scene: r#"space"#,
        format: Some(r#"whatif-space"#),
        rules: r#"Two looks, rotated. whatif-space (preset space, 25-40 s, narrated): a space or Earth-scale question ("What if the Moon disappeared?", "What if Earth stopped spinning?", "What if you fell into a black hole?"), a new scene every line or two (title, earth, sun, orbit, compare, number, clock, impact, blackhole, surface, astronaut), the big moment on its own line with cam=close, the last line a strange true fact that makes people rewatch or comment. stick-whatif (preset stickman, bg dusk, 25-45 s, narrated): an everyday-life question ("What if you stayed awake for 24 hours?", "What if you only ate fast food for a month?", "What if you never used your phone again?"), the figure living through it one scene a line, each scene in a place (set=bedroom, office, street, park...) with weather when it fits, a big word on each number, the props that fit (clock, zzz, phone, coffee, sign=...). Open on the question itself, 6-10 words, and answer it in order of time ("After 8 minutes...", "Within a week...", "A year later..."): the clock is what keeps people watching. Every number and fact is real and from a source you checked (NASA, a university, a health agency or a peer-reviewed paper); say "about" when a source rounds. When scientists do not know, say so. No made-up deaths, disasters or "experts say" without a name. The user's product (if they set one) only when the question really is about it ("What if your PC never restarted?" for a PC tool): the last scene, by name, as the answer; never the hook. Most of these reels have no product at all: they grow the account. Those leave the logo, end card and disclaimer off (cta_seconds 0, disclaimer empty). Our own drawings and mascot only: never another channel's characters, art style copied scene for scene, intro or music; the look is flat and bright, the words are ours. Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new topic, a new opening line and new scenes each time, never the same first line twice, and keep mixing in the account's other styles. Narrated ones use a realistic AI voice: turn on TikTok's AI-generated label and Meta's AI info label when posting them. Post caption: the question, one line that dares a guess ("guess what happens at minute 9"), 3-5 hashtags (#space #science #whatif)."#,
        defaults: &[(r#"cta_seconds"#, r#"0"#), (r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"series"#,
        name: r#"AI trades for me"#,
        label: r#"series"#,
        about: r#"For AI trading products: one AI trading a prediction market by itself, as a running series ("I let an AI trade Kalshi. Day 3."). The real app screen, paper money, the result as it really went. People follow to see how it ends."#,
        best_on: r#"TikTok, Shorts, X"#,
        preview: r#"story-screen"#,
        scene: r#"clip"#,
        format: None,
        rules: r#"Only for an AI trading product the user makes (one that trades by itself in paper mode). A series: each part is the next day of one AI trading by itself in paper mode. Find the last part in the post log (query "day") and its numbers; this part is the next day (day 1 when there is none). Record the app while its AI is trading (the bundled recording for day 1), look at every frame (no keys, emails or account numbers), then preset clip: fit cover or blur, look meme, seconds 12-25, headline "I let an AI trade <exchange>. Day N." (the AI, the exchange, the day). stamps on what the screen shows: the market it picked, "TRADE PLACED", the paper balance or the scoreboard, as they really are. punches on the order and the result. captions: what it bet on and why, a few words each. Every number comes off the recording, and a losing day is shown like a winning one. "paper money" stays on screen (a caption or a stamp's small line) and disclaimer "Not financial advice.". Never "profit", "easy money" or a promise: the hook is the AI doing it by itself. End on the next part ("day N+1 tomorrow"). A wide app window: fit cover with game set to the panel that matters (moving with the action: "0 | x,y,w,h; 8 | x,y,w,h", fractions read off the frames), so its text reads on a phone; never the whole window shrunk to phone width."#,
        defaults: &[(r#"fit"#, r#"cover"#), (r#"look"#, r#"meme"#), (r#"disclaimer"#, r#"Not financial advice."#)],
    },
    StyleDef {
        id: r#"speed"#,
        name: r#"Speed demo"#,
        label: r#"speed"#,
        about: r#"The app doing its one big thing in 12-18 seconds: fast, a zoom punch on every click, captions word by word. Shows how easy it is."#,
        best_on: r#"TikTok, Shorts, X"#,
        preview: r#"story-screen"#,
        scene: r#"clip"#,
        format: None,
        rules: r#"create_reel preset clip with a real recording of the tool on this PC: the app's bundled recording (the user's brand profile lists it) or record_screen a fresh one (launch: its Start menu name). Look at every frame before using it: no personal data, wallets, emails or names on screen. fit cover or blur, look meme, zoom off, seconds 12-18: open on the result, then the clicks that get there, quick. punches on 3-5 clicks (the points from the frames). stamps on the payoff ("DONE", or the real number on screen). headline: what the viewer gets, 4-8 words ("Your AI trades Kalshi for you", "Fix stutter in one click"). captions: what happens, a few words each, timed to the clicks. Music only, or a voice reading the captions fast. The tool named in the last caption and the post caption, no end card. Trading tools in paper mode only, "Not financial advice." in disclaimer. A wide app window: fit cover with game set to the panel that matters (moving with the action: "0 | x,y,w,h; 8 | x,y,w,h", fractions read off the frames), so its text reads on a phone; never the whole window shrunk to phone width."#,
        defaults: &[(r#"fit"#, r#"cover"#), (r#"look"#, r#"meme"#), (r#"zoom"#, r#"false"#)],
    },
    StyleDef {
        id: r#"survival"#,
        name: r#"Survival story"#,
        label: r#"survival"#,
        about: r#"A second-person survival series drawn as a stickman: "You wake up. The power is out." A bar with the day, the time and a phone battery runs down, a rule card and a real survival fact land, and every part ends on a choice the comments vote on."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"stick-survival"#,
        scene: r#"stickman"#,
        format: Some(r#"stick-survival"#),
        rules: r#"create_reel format stick-survival (preset stickman), 25-40 s a part, narrated, told to the viewer in the second person ("You wake up...", "You hear..."). The hud field turns on the bar ("Day 1;06:40;100%"); flags day=, clock= and battery= move it on as the story goes (the battery only ever goes down unless the story charges it). One rule card a part (a prop rule=..., said out loud as a rule the viewer must follow), one fact card a part (a prop fact=..., a real survival fact from a source: the Red Cross, a government ready.gov-style guide, a wilderness manual), a new pose and prop every beat, cam=close on the twist. Put each scene in a place (set=bedroom, street, door, kitchen, store, forest, camp...) with weather that fits (weather=night, rain, storm, snow, fog), the figure walking in on a new place (enter=left), knock on a door scene, held things that matter to the story (torch, bottle, food, bag, key). Every part ends on a vote: the last beat has the prop vote=option A/option B, the line names both and ends "Comment A or B." Pass vote: {series, part, a, b} to create_reel with style survival, so the hub tracks the series like the vote style: count the votes about 12 hours after posting (record_votes, each person once, never invented), and the next part opens with the result ("Most of you said stay quiet."). 3-6 parts, then a finale. Keep it tense, not gory: no blood, no deaths shown, nothing a parent would mind; the danger is the clock, the battery and the choice. Made-up story, real facts. The user's product (if they set one) only where the story really needs it (a VPN on hotel Wi-Fi, a cleaner on the only laptop that works) and never in part 1; most parts have no product: logo, end card and disclaimer off. Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new topic, a new opening line and new scenes each time, never the same first line twice, and keep mixing in the account's other styles. Narrated ones use a realistic AI voice: turn on TikTok's AI-generated label and Meta's AI info label when posting them. Post caption: "Part N." plus the situation in one line, then "Comment A or B. Most votes decides part N+1." and 3-5 hashtags."#,
        defaults: &[(r#"hud"#, r#"Day 1;06:40;100%"#), (r#"captions"#, r#"words"#), (r#"cta_seconds"#, r#"0"#), (r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"tv"#,
        name: r#"Retro TV"#,
        label: r#"tv"#,
        about: r#"A calm true story or explainer played on an old CRT: our own glowing figures drawn in light on a dark screen, glowing line-art places, scanlines and bloom, static between channels and a switch-off at the end."#,
        best_on: r#"Shorts, Reels, TikTok"#,
        preview: r#"tv-story"#,
        scene: r#"tv"#,
        format: Some(r#"tv-story"#),
        rules: r#"create_reel format tv-story (preset tv), 30-60 s, narrated calmly at about 3 words a second (gap 0.1). Open on the strangest fact; then what and where, the problem, the fix or turn (a title like "SIGNAL BACK"), one calm closing line (end: the set switches off). Every line is acted by a glowing figure: who=, a new move every line (talk, point, think, type, phone, shock, sad, happy, wave, walk, run, shrug...), a prop for every thing the line names (laptop, chart, chart- for one going down, clock, phone, coin, letter, lock, bulb...), set= for a new place (static and a new channel), solo for lines about one person, a corner label for dates ("NOV 2023", "LIVE"). Tech, space, internet history and how-things-work stories suit it best. True stories checked from a source; say "reportedly" where accounts differ. Our own glowing cast only (neo, vee, rex, ada, max, kai), never a real person's likeness and never a real TV show's characters, logos or idents. Screen: color most of the time, green or amber for variety. Money and crypto stories told straight: no profit claims, no price calls, "Not financial advice." on the end; the user's product only where the story makes it the lesson, never as the hook. Voice: one voice reads it all (the user's default), calm and close. Every video different: a new story and a new first line each time, and keep mixing in the account's other styles."#,
        defaults: &[(r#"cta_seconds"#, r#"0"#)],
    },
    StyleDef {
        id: r#"pixel"#,
        name: r#"Pixel Theater"#,
        label: r#"pixel"#,
        about: r#"A story played like a little 16-bit game: our own pixel cast acts every line, the words type out in a game text box, choices pop up as a menu and the last line types out alone on black."#,
        best_on: r#"Shorts, Reels, TikTok"#,
        preview: r#"pixel-story"#,
        scene: r#"pixel"#,
        format: Some(r#"pixel-story"#),
        rules: r#"create_reel format pixel-story (preset pixel), 30-60 s, narrated at about 3 words a second (gap 0.1). Open on the strangest moment in one line; then who, when and what they wanted, the choice, what it cost or brought, and one quiet last line on black (end). Play it like a game: a new move every line (talk, think, shock, happy, sad, walk, run, jump, type, phone, fall...), a prop for every thing the line names (coin, cash, phone, letter, key, chest, chart, laptop, pizza...), the decision as a menu (choice=pay/wait: the first one is what they did), the HUD when money or chances move (coins=, hp=), a title card for a time jump ("YEARS LATER", "LEVEL 2", "GAME OVER"), set= to change places, a top label for dates. True stories checked from a source (dates, amounts), or a relatable everyday one told as a level; never a real game's characters, names, sprites, music or logos, and never a real person's likeness. Our own pixel cast only (pip, mo, ivy, zed, tok, lux), a new cast for a new story where it can. Money and crypto stories told straight: no profit claims, no "you could have", no price calls, "Not financial advice." on the end; the user's product comes in only where the story makes it the lesson, never as the hook. Voice: one voice reads it all (the user's default). Every video different: a new story and a new first line each time, and keep mixing in the account's other styles."#,
        defaults: &[(r#"cta_seconds"#, r#"0"#)],
    },
    StyleDef {
        id: r#"lecture"#,
        name: r#"Lecture"#,
        label: r#"lecture"#,
        about: r#"A one-minute lesson: your character stands in the corner like a teacher while a board above builds the lesson, a title, steps, a number or a stamp landing on the exact word that names it. Saved by people who want to remember it."#,
        best_on: r#"Reels, Shorts, TikTok"#,
        preview: r#"lecture-reel"#,
        scene: r#"lecture"#,
        format: Some(r#"lecture-reel"#),
        rules: r#"create_reel format lecture-reel (preset lecture), 40-60 s, narrated, one lesson a reel: a setting, a habit, a term, a mistake, a how-to people in the niche search for. The first line names the thing and why it matters in one breath; then what it is, why it happens, how to fix or use it, and the result. Each line puts one card on the board at the word that names it (at=word: the card lands as that word is said), a new card every one or two lines (title, steps, number, stamp, bars, card, a screen line with the real recording), clear to wipe the board between sections, act= for the teacher's gesture on a big moment. Menu paths, settings and numbers exactly as they are on a real machine today (record_screen or the tool's bundled recording when a step is shown); the user's product is the "how" in the fix section when it really does it (the user's brand profile), never the hook. A series name in the topic field ("PC BASICS #4") makes people follow for the next one. The last line is the end card: something to do next ("Save this for your next fresh install", "Follow for *one fix a day*"), never a promise the account does not keep. Trading and prediction-market tools: "AI trades for you, easy" in words only, never the bot's screens, a chart going up, P&L, wins, profit or "bet"; a plain risk line ("It can lose too.") and disclaimer "Not financial advice.". Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new topic, a new opening line and new scenes each time, never the same first line twice, and keep mixing in the account's other styles. Narrated ones use a realistic AI voice: turn on TikTok's AI-generated label and Meta's AI info label when posting them. Post caption: the lesson's name, the steps in one line when there are steps, "save this", 3-5 hashtags."#,
        defaults: &[(r#"disclaimer"#, r#""#)],
    },
    StyleDef {
        id: r#"uimotion"#,
        name: r#"UI motion"#,
        label: r#"uimotion"#,
        about: r#"One shape that keeps morphing through an app's screens, a button into a toggle into a search bar into a chart, with a cursor clicking each change on the beat. A satisfying loop that shows what the app does without a word."#,
        best_on: r#"X, Reels, TikTok"#,
        preview: r#"ui-morph"#,
        scene: r#"morph"#,
        format: Some(r#"ui-morph"#),
        rules: r#"create_reel format ui-morph (preset morph), 8-16 s, 8-12 states, no voice, music only (bed pulse at bpm 120, or phonk), loop on so the last state morphs back into the first. The states tell the app's story in order: the button that starts it, what you set (toggle, slider, input, search), what happens (loader, progress, notify, message), and the payoff (graph, panel, player, window with the real recording), ending on the logo or one word. Every text on the states is the app's real wording, short (1-3 words a state); numbers only as the app really shows them. The user's product (if they set one): its real feature names from the user's brand profile, the logo state last. The post caption says what the app is in one line. Pick look light or dark to match the app, the accent from the brand colours; vary the order of states, the colours and the speed between reels so no two look the same. Trading and prediction-market tools: "AI trades for you, easy" in words only, never a chart going up, P&L, wins, profit or "bet"; a plain risk line ("It can lose too.") and disclaimer "Not financial advice.". Post caption: what it does in one line, the link, 2-4 hashtags (#uidesign #motiondesign plus the niche)."#,
        defaults: &[(r#"voiceover"#, r#"false"#), (r#"bed"#, r#"pulse"#), (r#"bpm"#, r#"120"#), (r#"loop"#, r#"true"#)],
    },
    StyleDef {
        id: r#"myth"#,
        name: r#"Myth busted"#,
        label: r#"myth"#,
        about: r#"A thing everyone believes, the evidence, then BUSTED or TRUE slammed on screen."#,
        best_on: r#"Every platform"#,
        preview: r#"story-myth"#,
        scene: r#"story"#,
        format: Some(r#"myth-vs-data"#),
        rules: r#"Start from format myth-vs-data. One myth per reel, stated in the first beat the way people say it; then what is actually true, with the number or the screen; then the verdict stamp (BUSTED / TRUE / HALF TRUE); then what to do instead. Sources in the kicker."#,
        defaults: &[(r#"theme"#, r#"light"#), (r#"loop"#, r#"true"#)],
    },
    StyleDef {
        id: r#"wyr"#,
        name: r#"Would you rather"#,
        label: r#"wyr"#,
        about: r#"Rapid A-or-B choices with a 3-2-1 countdown on each. Everyone has an opinion, so the comments fill up on their own."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"story-wyr"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels of 3-5 poll beats: each headline is one "Would you rather" choice naming both sides (*accent* the two), the poll field a holds two short labels that fit the pills (about 9 letters each, e.g. "1 BTC;$10K"), said out loud with pause=0.3. Choices from the brand's world, both sides tempting. Last beat: "Comment your picks." (follow). No profit promises inside the choices."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"quiz"#,
        name: r#"Guess what happened"#,
        label: r#"quiz"#,
        about: r#"A real chart cut off at the big moment, a poll ("up or down?"), then the reveal stamped on screen. People rewatch to check their guess."#,
        best_on: r#"Shorts, TikTok, X"#,
        preview: r#"story-quiz"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels: the setup chart (real data up to the moment), a poll beat "Up;Down" (or two outcomes) with "Guess before the reveal.", then the real chart continuing (dark wipe) and a stamp with the result. Real, sourced data only, the date in the kicker. Never frame the answer as a trading signal; "Not financial advice." on market ones."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"tier"#,
        name: r#"Tier list"#,
        label: r#"tier"#,
        about: r#"Things ranked S to F on a tier board, one at a time, with a one-line reason each. Rankings start arguments, and arguments are comments."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"story-tier"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels: a hook beat ("Ranking every way to store a seed phrase"), then one tier beat per item (a = "S:Item", the line gives the reason), 5-7 items, then "Where would you put them? Comment." (follow). Rank on facts you can say out loud. Never rank trading tools by profit, and never put a competitor in F without a fact that shows why."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"chat"#,
        name: r#"Text story"#,
        label: r#"chat"#,
        about: r#"A phone chat that types itself out, message by message, with pops and music. The story is in the messages: a scam DM, a friend with a bad idea, a deal that is too good."#,
        best_on: r#"TikTok, Reels, Shorts"#,
        preview: r#"story-chat"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels made of chat beats (a = messages, ">" = mine; b = the contact). 4-6 beats, 2-3 messages each; the narrator reads them. Kicker "STORY" (they are made up, so never present one as a real conversation or use a real person's name or handle). Build to a twist, then the lesson (stamp or steps): how to spot it, what to do. Scam stories show the scam failing, never a working how-to."#,
        defaults: &[],
    },
    StyleDef {
        id: r#"tips"#,
        name: r#"One-tip tutorial"#,
        label: r#"tips"#,
        about: r#"One useful tip per video with the exact steps on screen, acted out by a cartoon mascot. Fast to watch, easy to save."#,
        best_on: r#"TikTok, Shorts"#,
        preview: r#"story-cartoon"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels in art cartoon, 15-25s: the problem in the first beat, the exact steps (steps visual, real menu names and keys), the result, then "Follow for one tip a day." One tip per video; a tool appears only when it is the tip."#,
        defaults: &[(r#"art"#, r#"cartoon"#)],
    },
    StyleDef {
        id: r#"case"#,
        name: r#"Scam autopsy"#,
        label: r#"case"#,
        about: r#"True-crime for crypto: one real rug, hack or scam, taken apart beat by beat. Where the money went, and the red flags anyone could have seen."#,
        best_on: r#"Shorts, Reels, X"#,
        preview: r#"story-case"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels, dark look (theme dark, bed ambient), 30-45s. Only real, reported cases: the date and sources in the kicker, every number from those sources. The hook is the loss or the twist; then how it worked (wallet / flow / chart), the moment it collapsed (stamp), and the red flags as steps. Say "reportedly" where the sources do; never name a private person as a criminal. The tool appears only if it would have shown a red flag, without promising it would have saved anyone."#,
        defaults: &[(r#"theme"#, r#"dark"#), (r#"bed"#, r#"ambient"#)],
    },
    StyleDef {
        id: r#"dumb"#,
        name: r#"Dumb edit"#,
        label: r#"dumb"#,
        about: r#"Absurd 5-15 second shitpost edits: a normal moment, then a sudden zoom with a deep boom, a deep-fried freeze frame, an air horn. Made to be rewatched and sent around."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"meme-dumb"#,
        scene: r#"meme"#,
        format: Some(r#"dumb-edit"#),
        rules: r#"create_reel preset meme (or format dumb-edit): 1-4 panels, 5-15 s in all, layout over (the picture fills the screen, the caption on top). The setup panel plays it straight; the punchline stacks the edit at one moment: zoom (onto the face or the detail: zoom=x,y) with boom and shake, or freeze with scratch, or fry with bass, or flash with horn. Effects at the exact second (zoom@1.4=0.5,0.35 boom@1.4 shake@1.4). Source: a part of a clip (screen panels on fields.video: a saved stream clip, the user's own footage from the Memes folder via list_media, a screen recording), a picture from the Memes folder, an old public-domain film (find_archive kind film, save_archive; credit in the post caption), or the mascot (char panels). Captions in the voice of shitpost pages: "bro thought...", "nah because why did he...", "the way he...", lowercase, a few words. Music: none (the hits carry it) or phonk. loop on so the end runs back into the start. Follow the account's tone (its account line; Styles page): clean = nothing a parent would mind, no swearing ("jerk", not "a-hole"); edgy = dark humour and mild swearing, strong words censored on screen and in the voice line ("f*ck" on screen, "freaking" read out); raw = swearing allowed, written and said as people say it. In every tone: no slurs, no sexual content, nothing about minors and sex or self-harm, no real violence shown, nothing that targets a real private person; those get accounts struck. It is not a brand reel: no product, logo, end card, link or disclaimer on the video or in the caption (the preset leaves them off), unless the user asked for them. The account's niche is the topic when there is one. Post caption: a few words or one emoji-free line, 3-5 hashtags."#,
        defaults: &[(r#"layout"#, r#"over"#), (r#"bed"#, r#"none"#), (r#"loop"#, r#"true"#)],
    },
    StyleDef {
        id: r#"vote"#,
        name: r#"Comment vote story"#,
        label: r#"vote"#,
        about: r#"A story told in parts. Each part ends on a choice, viewers vote A or B in the comments, and the most votes decide what happens in the next part. The comments are the point, so each part pulls people back for the next."#,
        best_on: r#"TikTok, Shorts, Reels"#,
        preview: r#"story-vote"#,
        scene: r#"story"#,
        format: Some(r#"vote-story"#),
        rules: r#"A series of short parts (20-35s) with the mascot as the main character (art ps2 or cartoon, the same art for the whole series). Start from format vote-story, and pass vote: {series, part, a, b} to create_reel. Part 1 sets up one situation people care about (in the brand's world: a wallet, a coin, a PC that will not boot, a sketchy download). Every part ends on a real choice with two options, both tempting, shown with a poll beat: the headline names both options ("*A:* pay the expert. *B:* guess it himself."), the poll field a is just "A;B" (the pills fit about 8 letters), and the line is said out loud, ending "Comment A or B." Title the video and the caption "Part N", and end the caption with "Comment A or B. Most votes decides part N+1." From about 12 hours after a part is posted, read its comments on every platform it is on, count each person once, only for a clear A or B, and record_votes. Never invent or round up votes. With no votes at all, pick the option that makes the better story and say so in the next part ("Nobody voted, so the mascot chose..."). The next part opens with the result ("You picked B: ...") and what happened, then the next choice. Post it on the same platforms as the last part. End a series after 3-6 parts with a finale that wraps it up, then start a new one. Keep it honest: choices with money in them show what really tends to happen (no promised profits; "Not financial advice." when trading is in it). The product appears only where the story naturally needs it."#,
        defaults: &[(r#"art"#, r#"ps2"#), (r#"bed"#, r#"pulse"#), (r#"loop"#, r#"false"#), (r#"cta_seconds"#, r#"0"#)],
    },
    StyleDef {
        id: r#"retro"#,
        name: r#"PS2 quest"#,
        label: r#"retro"#,
        about: r#"An early-2000s console look: the story is a "side quest" told in a game dialogue box, in a foggy low-poly world."#,
        best_on: r#"Shorts, TikTok"#,
        preview: r#"story-ps2"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels in art ps2, framed as a game: "Side quest:" in the first line, each step a stage, "Quest complete." at the end. Works for checklists, how-tos and explainers."#,
        defaults: &[(r#"art"#, r#"ps2"#)],
    },
    StyleDef {
        id: r#"toy"#,
        name: r#"3D mascot"#,
        label: r#"toy"#,
        about: r#"A glossy, toy-like 3D mascot in a soft studio. Friendly, brand-mascot feel for explainers and warnings."#,
        best_on: r#"Reels, Facebook"#,
        preview: r#"story-3d"#,
        scene: r#"story"#,
        format: None,
        rules: r#"Story reels in art 3d: a short relatable moment, the mascot reacts, then the fix. Calm music (bed lofi or ambient)."#,
        defaults: &[(r#"art"#, r#"3d"#), (r#"bed"#, r#"lofi"#)],
    },
];

static FORMATS: &[FormatDef] = &[
    FormatDef {
        id: r#"vote-story"#,
        scene: r#"story"#,
        name: r#"Comment vote story"#,
        rules: r#"One part of a story series (the vote style): the mascot hits a choice, viewers vote A or B in the comments, the most votes decide the next part. Pass vote: {series, part, a, b} to create_reel. Structure: (1) Part 2 on: the result first ("You picked B."), then what happened (character beat). (2) The situation, big and specific (character beat with a big word or number). (3) The twist that forces a choice (character beat). (4) The choice: the headline names both options ("*A:* ... *B:* ..."), poll visual with a = "A;B", said out loud, ending "Comment A or B." (pause=0.4). (5) Most votes decides part N+1 (wave). Hooks that fit: The stakes first (“The mascot found 10,000 SOL.”) / The result first, from part 2 on (“You picked B. Bad idea.”) / The question first (“What would you do?”)."#,
    },
    FormatDef {
        id: r#"would-you-copy"#,
        scene: r#"story"#,
        name: r#"Would you copy this?"#,
        rules: r#"Show a wallet that looks great, ask the viewer to commit in the comments, then reveal what copiers actually got. Drives comments and watch-through. Structure: (1) Hook: the wallet’s best number, big (number). (2) Its record, checked row by row (wallet). (3) The question, with a silence so people answer (poll, pause=0.4). (4) The reveal: what copying it did (chart, dark wipe). (5) The verdict, stamped (stamp). (6) Why: the mechanism in one picture (lag / flow / steps). (7) What to do instead, with the tool (card). (8) Follow for the next one (follow). Hooks that fit: The wallet’s profit first (“This wallet made $48K last month.”) / The question first (“Would you copy this wallet?”) / The twist first (“Everyone who copied this wallet lost money.”) / A dare (“Pick before the reveal.”)."#,
    },
    FormatDef {
        id: r#"explainer"#,
        scene: r#"story"#,
        name: r#"30-second explainer"#,
        rules: r#"One idea (copy lag, slippage, front-running, fees) explained with one diagram per beat. Gets saves. Structure: (1) Hook: the question people actually have (title). (2) The setup in one picture (lag / flow / steps). (3) The cost, as one number (number). (4) Where it goes (flow / bars). (5) The takeaway in one line (title, dark). (6) Follow (follow). Hooks that fit: The question (“Why does copy trading lose money?”) / The number (“Copying costs you 2.4% per trade. Here’s where it goes.”) / “In 30 seconds:” / The myth (“Copying a winner doesn’t make you a winner.”)."#,
    },
    FormatDef {
        id: r#"myth-vs-data"#,
        scene: r#"story"#,
        name: r#"Myth vs data"#,
        rules: r#"Put a popular claim on screen, test it with our recorded data, stamp the verdict. Gets shares and comment arguments. Structure: (1) The myth, quoted (title with a/“MYTH?”). (2) How we tested it (dots / steps). (3) The data (bars / chart). (4) The verdict (stamp, dark wipe). (5) The nuance: why (lag / flow). (6) The tool (card), then follow. Hooks that fit: The myth as a quote (“Just copy the top wallet.”) / The verdict first (“Copying the top wallet lost money. We checked.”) / “Is this true? We tested it.”."#,
    },
    FormatDef {
        id: r#"paper-diary"#,
        scene: r#"story"#,
        name: r#"Paper-trade diary"#,
        rules: r#"An episode series: “Day N of copying the top wallet, paper money.” Gives people a reason to follow. Show losses as plainly as wins. Structure: (1) Day number + “paper money” (title). (2) What it did today (wallet). (3) Balance so far (chart). (4) Today’s result, signed (number). (5) One thing learned (title, dark). (6) Tomorrow’s episode (follow). Hooks that fit: “Day 4 of copying the top wallet. Paper money.” / The result first (“Day 4: down 3.1%.”) / A tease (“Day 4 is where it went wrong.”)."#,
    },
    FormatDef {
        id: r#"news"#,
        scene: r#"story"#,
        name: r#"Same-day news story"#,
        rules: r#"A real on-chain event told in beats the day it happens (the Sable-style news desk). Speed matters more than polish. Structure: (1) Dateline + the event in one line (title / number). (2) What happened, step by step (flow / steps / chart). (3) The number that matters (number / dots). (4) Why it matters to a normal trader (title, dark). (5) What we built for it (card), follow. Hooks that fit: The event (“Yesterday one wallet dumped $2M of a coin in 4 seconds.”) / The victim (“10,939 wallets were still holding.”) / The question (“How did one wallet see it first?”)."#,
    },
    FormatDef {
        id: r#"pov"#,
        scene: r#"story"#,
        name: r#"POV meme (no voice)"#,
        rules: r#"A 6–9 second text-and-diagram joke that loops. Cheap to post often; add a trending sound in the Instagram app when posting. Structure: (1) The POV line with the situation (lag / chart). (2) The punchline (stamp). (3) Loops back to the start. Hooks that fit: “POV: you copied the whale 4 seconds late.” / “Me after copying the top wallet:” / “The whale vs the people copying the whale:”."#,
    },
    FormatDef {
        id: r#"reddit-story"#,
        scene: r#"narrated"#,
        name: r#"Reddit story"#,
        rules: r#"The reddit style: a post card with the title, then the story read fast over a moving background with word-by-word captions, ending on a question that starts arguments in the comments. Every line here is an example story: write your own. Structure: (1) Post card (visual post): the title is the hook, a = "r/community · u/made-up-name · 6h", b = votes;comments. (2) Setup: who, where, the rule or the situation, with one specific detail. (3) The problem builds, two or three lines. (4) The twist (effects zoom boom on this line only). (5) What happened after, one or two lines. (6) The question to the viewer ("So, am I the jerk?"). Hooks that fit: A moral dilemma in the title ("AITA for ... after she ...?") / A shocking detail first ("My sister sold my car while I was on vacation") / A "Part 2" title that promises the payoff."#,
    },
    FormatDef {
        id: r#"greentext"#,
        scene: r#"narrated"#,
        name: r#"Greentext"#,
        rules: r#"The greentext style: ">be me" lines stacking on an imageboard post, read deadpan, a hit on the punchline. Every line here is an example: write your own. Structure: (1) >be me, and who you are in a few words. (2) The setup, one tiny line at a time. (3) It escalates. (4) The twist or self-own (effects zoom boom or scratch). (5) One last deadpan line. Hooks that fit: ">be me" plus an oddly specific detail / A ">tfw" feeling everyone knows / A ridiculous goal in line one."#,
    },
    FormatDef {
        id: r#"meme-slides"#,
        scene: r#"meme"#,
        name: r#"Meme slideshow"#,
        rules: r#"The meme style: 3-7 relatable memes in a row, hard cuts with a pop, hub-made music. Use pictures from the Memes folder (list_media), the mascot, or text panels. Every panel here is an example: write your own. Structure: (1) The most relatable one first (it is the thumbnail). (2) Two to five more on the same feeling, each a different angle. (3) The strongest last, with one effect (zoom boom or fry bass). Hooks that fit: "me when..." with a feeling everyone has / "nobody: / me:" / "pov:" in the viewer's shoes."#,
    },
    FormatDef {
        id: r#"dumb-edit"#,
        scene: r#"meme"#,
        name: r#"Dumb edit"#,
        rules: r#"The dumb style: a short absurd edit, a straight setup then the punchline hit with stacked effects (zoom + boom + shake, freeze + scratch, fry + bass). Every panel here is an example: write your own. Structure: (1) The setup, played straight (1.5-4 s). (2) The punchline: the edit lands on one exact moment (zoom@s=x,y boom@s shake@s). (3) Optional: a deep-fried reaction to end on (fry bass). Hooks that fit: "bro thought..." / "nah because why did he..." / "the way he..."."#,
    },
    FormatDef {
        id: r#"stick-explainer"#,
        scene: r#"stickman"#,
        name: r#"Stickman explainer"#,
        rules: r#"The stickman style, narrated: a "why / how" question, the cause acted out in quick scenes, the fix on a real screen, the result. 45-65 s. Every line here is an example: write your own, with real facts. Structure: (1) The question the viewer can't answer (cam=close, a big word like WHY?). (2) The cause, one scene per sentence: a new pose or prop every beat. (3) The turn: "here's the fix" (bulb or exclaim). (4) The fix on a real screen (screen=second or laptop=second with the recording). (5) The result (cheer or thumbsup, win), then one line to save or follow. Hooks that fit: "Why does your PC get slower every year?" / "Nobody tells you this setting is on by default." / "Why your mouse feels like it's on ice."."#,
    },
    FormatDef {
        id: r#"stick-versus"#,
        scene: r#"stickman"#,
        name: r#"Stickman versus"#,
        rules: r#"The stickman style, wordless: two named figures in the same situation, one doing it the hard way, one the smart way; the winner lights up. 10-25 s, music only, loops. Every line here is an example: write your own. Structure: (1) The setup line for both (captions title): "Same game. *Same PC.*" (2) What goes wrong, both react (poseA/poseB). (3) What each one does about it: the hard way vs the smart way (the smart one on a laptop or screen prop with the real recording). (4) The payoff: win=a or win=b and a big word. (5) The post caption ends "Which one are you?" Hooks that fit: "Same game. Same PC." / "Same deadline. Same tools." / "Overthinker vs Doer"."#,
    },
    FormatDef {
        id: r#"ui-morph"#,
        scene: r#"morph"#,
        name: r#"UI motion"#,
        rules: r#"The uimotion style: one shape morphs through 8-12 of an app's states on the beat, a cursor clicking each change, looping. 8-16 s, music only. Every state here is an example: use the app's real wording. Structure: (1) The button that starts it (the first click) (2) What you set: toggle, slider, input or search (3) What happens: loader, progress, notify or message (4) The payoff: graph, panel, player or the real recording in a window (5) The logo or one word, then it loops Hooks that fit: The first state is the hook: one word the viewer wants ("Get started", "Clean", "Boost")."#,
    },
    FormatDef {
        id: r#"lecture-reel"#,
        scene: r#"lecture"#,
        name: r#"Lecture"#,
        rules: r#"The lecture style: the character teaches in the corner, the board builds the lesson card by card on the exact word. 40-60 s, narrated. Every line here is an example: write your own, with real facts. Structure: (1) What it is and why it matters (title card at=its name) (2) Why it happens (stamp or number on the key word) (3) How to fix or use it (steps, or a screen line with the real recording; clear between sections) (4) The result (stamp) (5) The end card: what to do next Hooks that fit: "Windows has a mouse setting called Enhance pointer precision." / "Your PC has a setting that slows your games down." / "This is why your Wi-Fi drops at night."."#,
    },
    FormatDef {
        id: r#"whatif-space"#,
        scene: r#"space"#,
        name: r#"What if (space)"#,
        rules: r#"The whatif style in space: one impossible question answered in order of time, a new flat space scene every line or two, the astronaut floating along. 25-40 s, narrated. Every line here is an example: write your own, with checked facts. Structure: (1) The question (title) (2) The first thing that happens, with its time (clock or number) (3) What changes, scene by scene, in order of time (4) The big moment on its own line (cam=close) (5) A strange true fact to end on Hooks that fit: "What if the Sun vanished right now?" / "What if Earth stopped spinning for one second?" / "What if the Moon was gone tomorrow?"."#,
    },
    FormatDef {
        id: r#"stick-whatif"#,
        scene: r#"stickman"#,
        name: r#"What if (stickman)"#,
        rules: r#"The whatif style as a stick-figure cartoon at dusk: an everyday question lived through one scene a line, the numbers as big words. 25-45 s, narrated. Every line here is an example: write your own, with checked facts. Structure: (1) The question (cam=close, a big word like WHAT IF?) (2) The first stage, with its time (a clock prop) (3) What gets worse, one scene a line, each number a big word (4) The worst point (fall, shock, push) (5) The way back, or a strange true fact Hooks that fit: "What if you stayed awake for 24 hours?" / "What if you drank only coffee for a week?" / "What if you never looked at your phone again?"."#,
    },
    FormatDef {
        id: r#"stick-survival"#,
        scene: r#"stickman"#,
        name: r#"Survival story"#,
        rules: r#"The survival style: one part of a second-person stickman survival series with a day / time / battery bar, a rule card, a real fact card and an A or B vote at the end. 25-40 s, narrated. Pass vote: {series, part, a, b} and style survival to create_reel. Every line here is an example: write your own, with real facts. Structure: (1) Part 2 on: the vote result first (2) The situation, second person ("You wake up...") (3) A rule card (rule=...) said as a rule (4) A real fact card (fact=...) (5) The twist, with the bar moving on (day=, clock=, battery=) (6) The vote (vote=A/B), ending "Comment A or B." Hooks that fit: "You wake up. The power is out." / "Your phone has 9% left. Nobody knows where you are." / "You hear knocking. It is 3 AM."."#,
    },
    FormatDef {
        id: r#"cutaway-build"#,
        scene: r#"cutaway"#,
        name: r#"Backyard cutaway"#,
        rules: r#"The cutaway style: the ground under a house cut open in 3D, one build a line, a running total. 25-40 s, narrated. Every line and price here is an example: write your own, with prices from a real source. Structure: (1) The setup: "You just bought a house with a big backyard." (2) The first build, small and normal (pool, garden) (3) Bigger and stranger, one a line, each with its cost (4) The biggest on its own line (cam=close) (5) The question: "Would you build this?" (cam=wide) Hooks that fit: "You just bought a house with a big backyard." / "How deep can you dig before it gets illegal?" / "This is what a $200,000 backyard looks like."."#,
    },
    FormatDef {
        id: r#"dio-grow"#,
        scene: r#"diorama"#,
        name: r#"3D diorama: build it up"#,
        rules: r#"The diorama style, building up: a little 3D world that fills up one line at a time while a number climbs in the corner (how a company, a city block, a farm or a launch site grows). 25-40 s, narrated. Every line and number here is an example: write your own; a real company's story uses its real dates and numbers. Structure: (1) The small start (one piece, cam=close) (2) The first win (3) It grows, a few pieces a line, the counter climbing (4) The big jump (-old pieces, new big ones, cam=low) (5) One line to end on (cam=orbit) Hooks that fit: "Day one. A garage, a desk and you." / "This is how a $1 billion company starts." / "Watch this empty lot turn into a city."."#,
    },
    FormatDef {
        id: r#"dio-time"#,
        scene: r#"diorama"#,
        name: r#"3D diorama: years pass"#,
        rules: r#"The diorama style, time passing: the same little world over years (age=10, 100, 1,000, 10,000), weathering, rusting, falling in and going back to nature, a year counter climbing and a title for each jump. 25-40 s, narrated. Every line here is an example: write your own, told with "could" from real estimates. Structure: (1) The scene today, all its pieces (2) Everyone leaves (3) Each jump in time on its own line, with its title and the year (4) The last state, close or orbiting (5) A question to end on Hooks that fit: "This is your house. Today." / "What happens to a city if everyone leaves?" / "Your car, 500 years from now."."#,
    },
    FormatDef {
        id: r#"dio-disaster"#,
        scene: r#"diorama"#,
        name: r#"3D diorama: disasters"#,
        rules: r#"The diorama style, one little town and what nature could do to it: an earthquake (cracks, leaning walls), a tornado (people, cars and loose things go up with it, roofs come off), a tsunami (one wave, then a lake), a volcano and a meteor, each on its own line with its name as the title. 20-35 s, narrated. Every line here is an example: write your own, with real facts (magnitudes, wind speeds, wave heights from a real source). Structure: (1) The town, all its pieces (2) One disaster per line, its name as the title and one real fact about it (3) The aftermath, wide (4) A question to end on Hooks that fit: "Pick the disaster your town survives." / "This is what each disaster does to the same street." / "Your town vs five disasters."."#,
    },
    FormatDef {
        id: r#"dio-versus"#,
        scene: r#"diorama"#,
        name: r#"3D diorama: two blocks"#,
        rules: r#"The diorama style with two blocks, one over the other (Blocks two): the same start, then a line with block=1 or block=2 changes only one of them, so the two drift apart (left alone vs looked after, before vs after, us vs them). Each block has its own name, counter, weather and camera. 20-35 s, narrated. Every line here is an example: write your own, told with "could" where it is an estimate. Structure: (1) Both blocks the same (a line without block=) (2) What happens to the top one (block=1) (3) What happens to the bottom one (block=2) (4) Time passes on one or both (5) The lesson, one line Hooks that fit: "Two houses. Same street. Same year." / "Same money, two choices." / "Left alone vs looked after."."#,
    },
    FormatDef {
        id: r#"blox-rant"#,
        scene: r#"blox"#,
        name: r#"Blocky rant"#,
        rules: r#"The blox style, narrated: one blocky avatar rants or tells a small story to the camera, a new move on every line, the camera cutting in on the punchline. 25-45 s. Every line here is an example: write your own, with real facts. Structure: (1) The complaint or claim in one line, said to the viewer (cam=close, a big word like BRO?). (2) Why, one scene per sentence: a new move every beat, a sign or a prop where it helps. (3) The big moment (cam=low or cam=far, angry / shock / run). (4) The fix or the turn: type at the desk, or a screen=second panel with the real recording. (5) The result (cheer, win), then one line to save or follow. Hooks that fit: "Your PC is not slow. It is busy." / "Nobody told you this setting is on." / "I did this for a week so you do not have to."."#,
    },
    FormatDef {
        id: r#"blox-skit"#,
        scene: r#"blox"#,
        name: r#"Blocky skit"#,
        rules: r#"The blox style, wordless: two named blocky avatars, one situation, chat bubbles instead of a voice, a fall or a shock as the punchline. 12-25 s, music only, loops. Every line here is an example: write your own. Structure: (1) The setup as the title caption ("My PC with *40 tabs* open"), both avatars on stage with their name tags. (2) What each one says or does: bubbles of 2-6 lowercase words, "moveA/moveB" on every beat. (3) The punchline: one avatar falls, runs or freezes; one effect on it (boom, shake). (4) The last beat holds the result, with a big word. Hooks that fit: "My PC with 40 tabs open" / "Day 1 me vs day 30 me" / "Me explaining it / my friend who never listens"."#,
    },
    FormatDef {
        id: r#"ink-story"#,
        scene: r#"ink"#,
        name: r#"Ink cartoon story"#,
        rules: r#"The ink style: a true, strange story told fast by a narrator while our own caricature cast acts every line in hand-inked cels. Opens in the worst moment, then who, what they wanted, the turn, the twist and one closing line. 30-60 s. Every line here is an example: write your own, and check every fact. Structure: (1) Open in the middle of the worst or strangest moment, present tense, one line ("This man wants to dig up a whole landfill."). (2) Who this is and what they wanted (a time label like "2013" on the jump back). (3) The turn: the one mistake or decision, acted out with the thing it is about as a prop. (4) The twist: what it cost or what came back (a number, on an insert of the prop). (5) One closing line: the lesson or the sting (shot=close). Hooks that fit: "This man wants to dig up a whole landfill." / "He paid 10,000 bitcoin for two pizzas." / "She found $400 in a jacket. It was hers. From 2009."."#,
    },
    FormatDef {
        id: r#"tv-story"#,
        scene: r#"tv"#,
        name: r#"Retro TV story"#,
        rules: r#"The tv style: a calm, true story or explainer played on an old CRT set, our own glowing figures acting every line in glowing line-art places, static and a new channel between places, an on-screen title for the turn and the set switching off at the end. 30-60 s. Every line here is an example: write your own, and check every fact. Structure: (1) Open on the strangest fact, one line ("A computer from 1977 starts talking nonsense."). (2) What it is and where (a corner label with the year), one channel per place. (3) The problem, acted out with the thing it is about (a chart- going down, a laptop, a clock). (4) The fix or the turn: an on-screen title ("SIGNAL BACK", "PART 2"), then what changed. (5) One calm closing line, then the set switches off (end). Hooks that fit: "A computer from 1977 starts talking nonsense." / "This signal has been travelling for 40 years." / "The internet once fit on one floppy disk."."#,
    },
    FormatDef {
        id: r#"hose-story"#,
        scene: r#"hose"#,
        name: r#"Rubber hose story"#,
        rules: r#"The hose style: a true, strange story (a con, a famous blunder, an odd invention) told like a 1930s ink-and-paint cartoon, our own bouncing cast acting every line on old film, an iris between places and an art-deco title card for the time jump. 30-60 s. Every line here is an example: write your own, and check every fact. Structure: (1) Open on the strangest moment, present tense, one line ("This man is selling the Eiffel Tower."). (2) Where and when (a top sign like "1925"), and what they were after. (3) The trick or the mistake, acted out with the thing it is about as a prop. (4) A title card for the turn ("THE NEXT DAY", "MEANWHILE"), then what happened. (5) One closing line, close up, then the iris closes (end). Hooks that fit: "This man is selling the Eiffel Tower." / "In 1929 a man sold a bridge. Twice." / "Nobody believed the bank was empty."."#,
    },
    FormatDef {
        id: r#"pixel-story"#,
        scene: r#"pixel"#,
        name: r#"Pixel Theater story"#,
        rules: r#"The pixel style: a true or relatable story played like a little 16-bit game, our own pixel cast acting every line, the words typing out in a game text box, a choice menu at the turn, a HUD for money or lives, a pixel title card for the time jump, and a quiet last line typed alone on black. 30-60 s. Every line here is an example: write your own, and check every fact. Structure: (1) Open on the strangest moment, one line, with the HUD set (coins=, hp=) when the story is about money or chances. (2) Who, when and what they wanted (a top label like "MAY 2010" on the jump back). (3) The choice: the decision as a menu (choice=pay/wait), the first option is the one they took. (4) What it cost or what came back: the HUD changes (coins=0, hp=1), a title card for the time jump ("YEARS LATER"). (5) The last line typed alone on black (end): the quiet lesson. Hooks that fit: "He is about to pay 10,000 bitcoin. For pizza." / "Level 1: quit your job." / "She had 3 lives left. She used 2 in one week."."#,
    },
    FormatDef {
        id: r#"ps2-skit"#,
        scene: r#"ps2"#,
        name: r#"PS2 cutscene skit"#,
        rules: r#"The ps2 style: two or three of our own low-poly characters act out a relatable moment like an old console cutscene, a hard cut to a new shot every line, console subtitles. 15-35 s. Every line here is an example: write your own. Structure: (1) The setup line, the way someone really opens that conversation (wide or two-shot, the first set). (2) Back and forth, one short line each, a new move every line (talk, cross, smirk, drink); the shot cuts on its own. (3) The turn: the line everyone recognises, on a close-up (shot=close or push). (4) The reaction: facepalm, laugh, shock on the other one. (5) The tag: a time jump with a top label ("3 HOURS LATER", "2:14 AM") in a new set, one last line. Hooks that fit: "So... what are you up to these days?" / "Bro, why is your PC so loud?" / "Wait. You still have Windows updates on?"."#,
    },
    FormatDef {
        id: r#"blox-dance"#,
        scene: r#"blox"#,
        name: r#"Blocky dance"#,
        rules: r#"The blox style at its shortest: one avatar dancing under one relatable line, a new camera every couple of seconds. 7-12 s, music only, loops. The line here is an example: write your own. Structure: (1) One line as the title caption, the same on every beat ("me after fixing *one* bug"). (2) dance, groove and spin, one a beat, each with its own camera (cam=far, orbit, cam=low, push). (3) No ending: it loops. The post caption carries the rest. Hooks that fit: "me after fixing one bug" / "my PC after I closed one tab" / "when the download says 2 minutes left"."#,
    },
    FormatDef {
        id: r#"slides-tips"#,
        scene: r#"slides"#,
        name: r#"Slideshow: list"#,
        rules: r#"The slides style: a numbered list people swipe and save. A cover with the number and the promise, one item a slide, a last slide that says save it. Goes up as pictures (render_slides, browser_attach_slides) or as a video with music. Every slide here is an example: write your own, with real facts. Structure: (1) The cover: the number and what they get ("4 Windows settings to turn *off* today"), a small topic line above it. (2) One item a slide, numbered: what it is in 2-5 words, where to find it or what to do in a short list under it. (3) Every second or third item as a picture: a screenshot of the setting, zoomed onto the part that matters. (4) The last slide: a reason to save or send it (an end slide). Hooks that fit: "4 settings to turn off today" / "5 things your PC does behind your back" / "3 mistakes every new streamer makes"."#,
    },
    FormatDef {
        id: r#"slides-steps"#,
        scene: r#"slides"#,
        name: r#"Slideshow: step by step"#,
        rules: r#"The slides style as a how-to: the result on the cover, then each step with a real screenshot or a frame of a screen recording, and the result again at the end. Every slide here is an example: write your own, with real steps and real screens. Structure: (1) The cover: the result and how little it takes ("Stop apps from starting with *Windows*", "3 STEPS"). A number only when you measured it. (2) One step a slide: STEP 1 above, what to press as the title, the screenshot or recording frame under it (screen | second @x,y x2). (3) The result: what changed, shown. (4) The last slide: save it, and the tool or the link when there is one. Hooks that fit: "Fix a slow start in 3 steps" / "How to find what is eating your disk" / "Set this up once, never again"."#,
    },
    FormatDef {
        id: r#"slides-photo"#,
        scene: r#"slides"#,
        name: r#"Slideshow: photos"#,
        rules: r#"The slides style as a TikTok photo slideshow: a picture filling every slide, a few lowercase words on it. Pictures from find_images + save_images (Pinterest) or the Images folder; each one cropped, flipped or tinted and carrying our own words. Every slide here is an example and has no picture yet: write your own and put a saved picture path in each. Structure: (1) Slide 1, the hook: a line the viewer feels is about them ("things i stopped doing to my pc"), on the strongest picture. (2) One point a slide, 3-12 words, lowercase, numbered when it is a list; a smaller second line only when it adds something. (3) One look for all the pictures (same mood and colours); the words placed with pos= where the picture is calm. (4) The last slide: the payoff or the thing to save; the product, if any, said in passing. Hooks that fit: "things i stopped doing to my pc" / "small habits that fixed my setup" / "nobody told me this about windows"."#,
    },
    FormatDef {
        id: r#"ask-explainer"#,
        scene: r#"duo"#,
        name: r#"Ask the AI"#,
        rules: r#"The ask style: a person asks, the AI character answers. A claim people repeat, the asker's question, then three named parts on a board with a diagram per line and an honest check last. 45-70 s. Every line in it is an example: write your own, with real facts. Structure: (1) Cold open, full screen: the claim or number (chip), the asker's bubble ("is that true?"), "Three parts." (2) Part 1 (part=1), what it is: 3-5 lines, a diagram every line or two. (3) Part 2, how to do it: steps, or the real screen recording. (4) Part 3, the honest check: the asker's last doubt, the answer on a stamp. (5) The end card: "Send this to the friend who...", a next step, a small line. Hooks that fit: "One Windows setting is messing with your aim." / "People say this one click frees 20 GB." / "Everyone says you need a new PC for this."."#,
    },
];

/// All styles, in the original display order.
pub fn all() -> &'static [StyleDef] {
    STYLES
}

/// Look a style up by id, label or name (case-insensitive).
pub fn by_id(id: &str) -> Option<&'static StyleDef> {
    let t = id.trim();
    STYLES.iter().find(|s| s.id.eq_ignore_ascii_case(t) || s.label.eq_ignore_ascii_case(t) || s.name.eq_ignore_ascii_case(t))
}

/// All formats.
pub fn all_formats() -> &'static [FormatDef] {
    FORMATS
}

/// Look a format up by id.
pub fn format_by_id(id: &str) -> Option<&'static FormatDef> {
    let t = id.trim();
    FORMATS.iter().find(|f| f.id.eq_ignore_ascii_case(t))
}

/// The AI-facing description of a scene's fields and row formats, so an LLM can fill them.
/// Unknown scenes return an empty string.
pub fn scene_ai_help(scene: &str) -> &'static str {
    match scene {
        r#"story"# => r##"Scene "story" (Story): One real story told in beats: a narrated line per beat with words blurring in as they are spoken, one animated diagram per beat, sound effects on every change, loops back to the start.
Fields (set only the ones to change; every unset field keeps its default):
- kicker (text, default "ACME MIRROR · OUR DATA · 9.3M TRADES"): Dateline. Small caps line on the first beat: TOPIC · DATE · SOURCE
- beats (lines): Beats. One beat per line: seconds | headline | visual | a | b | say | flags. say = what the voice reads (default: the headline; - = silent); write numbers as words. flags (space separated): light / dark (this beat's look), wipe (colour wipe into the beat), pause=1.2 (silence before the line, for suspense), speed=0.95 (this line's pace). A beat stretches to fit its line. *word* = accent. Visuals: title (a big, b small) · number (a counts up, b label) · chart (a = values "0.2,0.5,7.3,15.1,0.6" or labelled "2010:41;2013:7500000", b = format "$%M", or "$~" for compact $41 / $7.5M / $1.26B; draws live with the labels along the bottom, red bracket on a crash) · coin (a = symbol "₿" or "SOL", b = label "10,000 BTC"; a gold coin spins in and lands) · flow (a = source labels "A;B;C;D;E" or a count, b = arrow label "983 SOL") · dots (a = count "10,939", b label; a field of dots fills while it counts) · wallet (a title, b = "Label:value;Label:value"; checking… then values) · bars (a = "Label:-9.9;*Highlight:-4.7;!Bad outcome:82.5", b unit; * = highlight, ! = red) · wallets (a big, b label) · lag (a = leader tag, b = follower tag) · steps (a = "One;Two;!Bad") · card (a title, b = "row;row") · follow (a button text, b line; a cursor clicks it) · poll (a = "Copy;Skip", b line; two answers and a 3-2-1 countdown, pair with pause=0.4) · stamp (a = verdict "BUSTED" or "−9.4%", b line; slams in with a hit) · crosshair (a = shapes "cross;dot;circle;t;chevron;x;plus;lineup", each optionally :#colour, b line; a game scene where the crosshair snaps through each shape every 0.5s, its name under it) · radar (a = sounds "Footsteps:left;Gunshot:right;Reload:front-left", each a name and a side: ahead, left, right, behind, front-left... or degrees, optionally :#colour; b line; a game scene with a ring round the crosshair that lights up on each sound's side, one sound a second, its name and side under it; footsteps amber, shots cyan; for Acme Radar) · tier (a = "S:Item", tiers S A B C D F; each tier beat drops one item onto a tier-list board that keeps the earlier ones, b = optional line under the board) · chat (a = messages separated by ; , ">text" = sent by me on the right, others received on the left; b = the contact name; the thread carries on across chat beats with the same contact, messages pop in as the line is read) · screen (shows the screen recording in, field video: a = the second to start at, optionally "@0.7,0.3 x2" to zoom 2x around that point; b = an optional callout under it) · cta (a title, b line) · none. Character beats (any art style; the mascot acts the line out, its mouth moves with the voice): talk · point (at the headline) · present · shrug · shock · cheer · think · wave · facepalm · sad · laugh. a = an optional big word or number that pops in above it ("−90%", "RUGGED"), b = a small line under that. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- card_by (text, default ""): Card maker line. Small line under the product name on card beats, e.g. "by <your brand>".
- video (file, default ""): Screen recording. The recording screen beats show (record_screen makes one). Each screen beat picks its own start second.
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.5"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "none"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.6"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3.4"): Reading speed (words/s). How fast the headline words light up
- motion (select kinetic|calm, default "kinetic"): Motion. kinetic = words pop in with highlight boxes on accents, zoom-through cuts with a whoosh, slow camera push, bursts when numbers and stamps land; calm = soft fades and blur
- theme (select dark|light, default "light"): Look. Default look; a beat can switch with the light / dark flag. light = clean keynote, dark = dark desk
- art (select flat|cartoon|ps2|3d, default "flat"): Art style. flat = clean motion graphics (the look and light / dark flags apply). cartoon = a toon-shaded mascot with ink outlines on bold colour, comic lettering. ps2 = an early-2000s console look: low-res, wobbly low-poly world, fog, dithering, the line in a game dialogue box. 3d = a glossy toy-like 3D mascot in a soft studio. In cartoon / ps2 / 3d the mascot is on screen every beat: character beats make it the star, diagram beats show it small, presenting.
- char_name (text, default "the mascot"): Character name. The mascot's name (shown on the ps2 dialogue box).
- char_color (text, default "#8B5CF6"): Character colour. Body colour as #RRGGBB (the brand colour).
- loop (toggle, default "true"): Loop back to the opening. The last beat fades into the first frame so the reel replays seamlessly (no end card)
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default "Replay of recorded trades · not financial advice"): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"##,
        r#"list"# => r#"Scene "list" (Top-N list): Headline, then repo-style rows land one per beat.
Fields (set only the ones to change; every unset field keeps its default):
- kicker (text, default "ACME TOOLS ▽"): Kicker
- headline (longtext): Headline
- items (lines): Rows. One row per line: name | description | badge
- beat (number 0.6..5, default "1.7"): Seconds per row
- hold (number 0..6, default "1.6"): Hold after last row
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"post"# => r#"Scene "post" (Post card): A social post types itself out, numbers tick up, a punchline lands.
Fields (set only the ones to change; every unset field keeps its default):
- name (text, default "Acme"): Display name
- handle (text, default "@example.com"): Handle. Use our own accounts only, never someone else's.
- verified (toggle, default "true"): Badge
- text (longtext): Post text
- likes (text, default "12.4K"): Likes
- reposts (text, default "1,982"): Reposts
- views (text, default "481K"): Views
- punch (longtext): Punchline
- cps (number 10..200, default "42"): Typing speed (chars/s)
- hold (number 0.5..6, default "2.2"): Punchline seconds
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default "Not financial advice."): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"stats"# => r#"Scene "stats" (Big numbers): One giant number per beat, counting up, with a glitch hit.
Fields (set only the ones to change; every unset field keeps its default):
- headline (longtext): Headline
- stats (lines): Numbers. One per line: value | label. Digits in the value count up.
- beat (number 0.8..5, default "1.9"): Seconds per number
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default "Not financial advice. Trading carries risk."): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"versus"# => r#"Scene "versus" (Versus): Two columns, rows tick in, verdict at the end.
Fields (set only the ones to change; every unset field keeps its default):
- headline (longtext): Headline
- left_name (text, default "A script you babysit"): Left name
- left_price (text, default "your weekend"): Left price
- right_name (text, default "Acme Trader"): Right name
- right_price (text, default "$0"): Right price
- rows (lines): Rows. feature | left | right. "yes"/"no" become ticks and crosses.
- beat (number 0.3..4, default "0.9"): Seconds per row
- verdict (text, default "Paper first. Live when you choose."): Verdict
- hold (number 0.5..6, default "2"): Verdict seconds
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default "Not financial advice."): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"terminal"# => r#"Scene "terminal" (Terminal): A dev terminal types commands and prints results under a hook.
Fields (set only the ones to change; every unset field keeps its default):
- headline (longtext): Hook (top)
- title (text, default "acme-trader — agent"): Window title
- lines (lines): Lines. "$ " = typed command, "✓ " = success, "! " = highlight, "> " = output, anything else = plain.
- cps (number 8..120, default "30"): Typing speed (chars/s)
- punch (longtext): Punchline
- hold (number 0.5..6, default "2.4"): Punchline seconds
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default "Not financial advice."): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"clip"# => r#"Scene "clip" (Clip + hook): A screen recording with a big hook on top and captions underneath.
Fields (set only the ones to change; every unset field keeps its default):
- video (file, default ""): Video. Screen recording or any clip.
- start (number 0..3600, default "0"): Start at (s)
- seconds (number 2..90, default "12"): Length (s)
- fit (select blur|cover|full|split, default "blur"): Framing. blur = whole frame over a blurred copy (landscape recordings). cover = fill 9:16, slightly dimmed for the hook. full = fill 9:16 untouched (a finished vertical video made elsewhere). split = a stream clip: the facecam on top, the gameplay below.
- cam (text, default ""): Facecam area. Split framing: where the streamer's camera is in the video, as "x,y,w,h" fractions of the frame (0.72,0.05,0.26,0.3 = top right). Empty = no camera: the gameplay fills the screen.
- game (text, default ""): Area to show. Split framing: the part of the frame to show below the camera (the gameplay). Cover framing: the part of the recording that fills the screen, e.g. the one panel that matters in a wide app window (desktop text is too small to read at phone width otherwise); it can move: "0 | x,y,w,h; 8.5 | x,y,w,h" glides to each area at its time (follow the action). "x,y,w,h" fractions of the frame. Empty = the middle of the whole frame.
- source (text, default ""): Source clip. The Twitch / Kick clip, or the YouTube video at the part's start (…&t=123s), this reel is cut from (clipping style): keeps the same clip from being used twice.
- sound (toggle, default "false"): Keep the clip's sound. Use the audio that is in the video file (a finished video with its own voice and music).
- zoom (toggle, default "true"): Slow punch-in
- look (select box|meme, default "box"): Text look. box = the hook and captions in solid boxes. meme = white heavy text with a black outline and no box, the way TikTok and meme pages write on video (POV reels).
- headline (longtext): Hook
- stamps (lines): Stamps. Big text slammed onto the middle of the video at a moment: "2.1 | 41 FPS", "7.5 | 144 FPS / after". "2.1-4 | text" sets how long it stays (else until the next one, at most 2.5 s); " / " adds a small line under it. Only numbers and words that are on the recording itself.
- punches (lines): Zoom punches. A quick zoom onto a spot of the video: "3.2 | 0.7,0.4" zooms at 3.2 s onto the point 70% across and 40% down (fractions of the video), "3.2 | 0.7,0.4 | 2 | 1.8" = 2x for 1.8 s (default 1.7x for 1.4 s). Not in split framing.
- captions (lines): Captions. One per line; spread evenly over the clip. Prefix "4.5 | text" to set a start time; a line with only a time ("6.2 |") clears the caption until the next one. Split framing shows them stream style: white outlined text, the word being said lit up.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default "Not financial advice."): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"narrated"# => r#"Scene "narrated" (Narrated story): A story read out over moving background footage, with big captions popping in a few words at a time. Opens on a forum post card (Reddit-style stories) or builds a greentext board.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per sentence or two: seconds | text | visual | a | b | say | flags. The text is what the captions show and, by default, what the voice reads (say = something else to read, - = silent); write numbers the way they are said. A line lasts as long as its voice (seconds is the least). Visuals: post (the opening post card: text = the post title, a = "r/sub · u/name · 7h", b = "upvotes;comments" like "18.4K;2,113"; the card stays up while the title is read) · green (greentext: the text is one or more lines of the post, each starting ">", separated by " / "; the lines stack up on one board across green lines in a row, the newest lit; the voice reads them without the ">") · image (a = an image file shown above the captions, b = an optional line under it) · none (just the captions over the background). Flags: pause=0.8 (silence before the line), speed=0.95. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- part (text, default ""): Part. A long story split into parts: "Part 1" shows on the post card and in the top corner. Empty = one video.
- board (text, default "Anonymous"): Board name. Greentext: the poster name at the top of the board.
- board_look (select classic|dark, default "classic"): Board look. Greentext: classic = the pale board with green text; dark = a dark board.
- bg (select runner|bounce|slice|video|none, default "runner"): Background. What plays behind the captions. Made by Phantom itself (no footage needed, nothing to claim): runner = a neon endless-runner track, bounce = a ball bouncing inside a spinning ring, slice = colour layers sliced off a block one by one (satisfying). video = the background video file (gameplay, parkour, soap cutting: the user's own from the Backgrounds folder, or a part saved from a YouTube video with save_clip), muted and looped. none = plain dark.
- video (file, default ""): Background video. With background "video": the footage behind the story (muted, loops, fills the screen).
- bg_start (number 0..36000, default "0"): Background starts at (s)
- bg_dim (number 0..0.8, default "0.15"): Background dim. Darkens the background so the captions read.
- captions (select words|line|off, default "words"): Captions. words = 1-3 words at a time, big in the middle, popping in as they are said (the Reddit-story look); line = the whole line, the word being said lit up; off = none.
- caption_color (select yellow|green|white|accent, default "yellow"): Word colour. Colour of the word being said.
- gap (number 0..1.5, default "0.12"): Pause between lines (s). Story channels read fast: a short gap keeps it moving.
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.35"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "none"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.35"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3.2"): Reading speed (words/s). How fast the captions go when there is no voice.
- loop (toggle, default "false"): Loop back to the opening
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default "none"): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default ""): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"meme"# => r##"Scene "meme" (Meme): Meme panels cut hard one after another: a picture, a clip or the mascot, with meme text, effects (zoom, shake, deep fry, flash) and meme sounds.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Panels. One panel per line: seconds | caption | media | a | b | say | flags. caption = the meme text (where it goes: layout). media: image (a = an image file: a meme template, a screenshot, a photo; b = bottom text in the impact layout) · screen (a part of the video field: a = the second to start at, optionally "@0.6,0.4 x2" to zoom there; b = bottom text in the impact layout) · char (the mascot acting it out: a = its move: talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh; b = a big word over it) · text (just the caption, big: a = white, black or notes for the look). Panels cut hard, each with a pop. say = what the voice reads on that panel when voice-over is on (default the caption; - = silent). Flags: top / impact / over (this panel's layout), pause=0.5. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- layout (select top|impact|over, default "top"): Text layout. top = the caption in a white bar above the picture (the modern meme); impact = big white outlined text at the top and the bottom of the picture (classic); over = the meme-look caption over the picture, which fills the screen (POV / reaction edits).
- video (file, default ""): Video. The clip screen panels show (a stream clip, a screen recording, the user's own footage).
- art (select 3d|cartoon|ps2, default "3d"): Mascot look. How the mascot in char panels looks.
- char_name (text, default "the mascot"): Character name
- char_color (text, default "#8B5CF6"): Character colour. Body colour as #RRGGBB.
- voiceover (toggle, default "false"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.7"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "goofy"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.55"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- loop (toggle, default "true"): Loop. No end card: the reel replays from the first panel.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default "none"): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default ""): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"##,
        r#"stickman"# => r#"Scene "stickman" (Stickman): A hand-drawn stick figure (or two side by side) acting the story out: poses with anticipation and overshoot, props, a moving camera, captions, the mouth moving with the voice. Narrated "why / how" explainers, or wordless versus clips where the payoff lights up in one colour.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Beats. One beat per line: seconds | caption | pose | word | props | say | flags. caption = the on-screen text (captions setting) and, by default, what the voice reads (say = something else to read, - = silent). pose = what the figure does: idle, talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh, thumbsup, angry, walk, run, sit, type, phone, sleep, fall (sit, type, sleep and phone bring their chair, desk, laptop or phone; type with a desk and laptop). Two figures (versus): "poseA/poseB", e.g. "think/type"; three: "talk/laugh/shock" (C: props, who=c, cam=c); the labels field names them; one pose = all do it. A third figure reacting in some scenes keeps the frame alive. The pose changes with a quick anticipation and overshoot, the mouth moves while the line is read. word = a big word that pops in above the figure ("FREE", "WHY?", "3 AM"), empty = none. props (; between them, B: = figure B's): desk, laptop, monitor, screen, phone, chart, sign, bubble, think, bulb, question, exclaim, sweat, robot, coffee, clock, zzz, fire, arrow, rule, fact, vote, torch, bottle, bag, key, food, money, tear. =value sets its text: sign=FREE (a sign the figure holds), bubble=text (speech bubble), think=text (thought bubble), arrow=text (an arrow at the figure with a label), chart=up|down|flat (a line chart that draws itself, no numbers). laptop, monitor, phone and screen show the screen recording (video field) from a second: laptop=12.5, screen=4 (screen = a big wall screen the figure points at: use it for real app footage people must read). robot = a little helper robot (for "the AI does it"). rule=text and fact=text = a card at the top instead of the captions ("rule=Never answer the door after dark", "fact=A person can last about 3 days without water"): the survival series' rule card and fact card. vote=option A/option B = the part's last beat, two choices at the top and "Comment A or B" ("vote=Break the door/Wait for help"). set=<place> puts the scene in a place: a real 3D set the flat figures stand in, with ink outlines and small things moving (world field: 3d, or flat for 2D ink lines) (it stays until the next set=; set=none clears it): bedroom, kitchen, office, classroom, hospital, store, street, city, door, forest, park, camp (door = the front of a house, camp = a tent and a campfire). Give every reel places: a new place every few lines keeps it moving, and changing place whips the camera across. weather=<kind> (stays until weather=clear): rain, snow, storm, wind, fog, night (storm flashes lightning on the beat that sets it). enter=left|right = the figure walks in from that side; exit=left|right = it walks out at the end of the line. knock = the door (set=door) shakes three times. crowd = people walk by in the back (street, city, park; leave it off for an empty street). More props: torch (a flashlight with a beam), bottle (water), bag (a backpack), key, food, money, tear (crying). Flags: cam=close (zoom on the speaker) / cam=a / cam=b (zoom on one figure) / cam=wide, push (slow push-in), win or win=a / win=b (that figure lights up in the highlight colour: the payoff), who=b (figure B speaks), day=3 / clock=06:40 / battery=40 (change the survival HUD from this beat on; the hud field turns it on), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- labels (text, default ""): Figure names. Two figures (versus): their names over their heads, "Overthinker;Doer". Empty = one figure, or two without names.
- figure (select cartoon|stick, default "cartoon"): Figure. cartoon = a big white head with real eyes, a coloured T-shirt, trousers, shoes and round hands (the polished stickman-cartoon look); stick = plain ink lines.
- world (select 3d|flat, default "3d"): Places. 3d = every place (set=...) is a real 3D set with ink outlines and moving details, the flat figures acting inside it, the camera always gliding (the 2.5D stickman look); flat = places drawn in 2D ink lines behind the figures.
- shirts (text, default "blue;orange"): Shirt colours. The cartoon figures' T-shirts, A;B: blue, orange, red, green, yellow, purple, black, white, grey, pink or a #hex colour.
- gear (text, default ""): Gear. What the figures wear, so a channel's figure is its own: "A:headphones;B:cap;B:bun". Choices: cap, headphones, glasses, tie, hair, bun (bun = a hair bun).
- bg (select paper|white|dark|chalk|dusk, default "paper"): Look. paper = black ink on warm paper; white = black on white; dark = white figures on black; chalk = chalk on a green board; dusk = dark figures against a sunset sky (the "what if" cartoon look).
- hud (text, default ""): Survival HUD. A bar at the top with the day, the time and a phone battery: "Day 1;06:40;100%" (empty = none). Beats change it with the flags day=2, clock=07:15, battery=40. For the survival series.
- highlight (select orange|yellow|red|green|cyan|accent, default "orange"): Highlight colour. The one colour on screen: the big word, the spoken word in the captions, the winner (win flag), charts and screens. Keep everything else ink.
- line (number 8..28, default "16"): Line weight. Ink thickness at full size.
- captions (select words|line|title|box|off, default "words"): Captions. words = 1-3 words at a time popping in as they are said; line = the whole line, the word being said lit up; title = the caption as plain text at the top (wordless versus clips); box = the line in a white box at the top (the relatable-skit look); off = none.
- video (file, default ""): Screen recording. The recording laptop, monitor, phone and screen props show (record_screen or a tool's bundled recording).
- gap (number 0..1.5, default "0.08"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.45"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "lofi"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.35"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3"): Reading speed (words/s). How fast the captions go when there is no voice.
- loop (toggle, default "true"): Loop back to the opening. The last beat runs back into the first (no end card).
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"blox"# => r#"Scene "blox" (Blocky avatars): One or two blocky game-style avatars in a small 3D world (a studded baseplate, a park, an obby path over lava, a city street) acting it out with stiff, snappy moves: narrated rants and stories, wordless two-avatar skits with chat bubbles, or a dance under one relatable line. Captions, a big word, name tags over the heads, a moving camera.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Beats. One beat per line: seconds | caption | move | word | props | say | flags. caption = the on-screen text (captions setting) and, by default, what the voice reads (say = something else to read, - = silent). move = what the avatar does: idle, talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh, thumbsup, angry, walk, run, jump, dance, groove, spin, sit, type, phone, sleep, fall. The moves are stiff and snappy on purpose (straight arms and legs, a quick snap into each one); the face changes with the move and the mouth moves while the line is read. walk and run turn the avatar sideways and slide the world past; sit brings a block to sit on, type a desk and a laptop, phone a phone, sleep lies down. Two avatars: "moveA/moveB", e.g. "sad/dance"; the names field puts a name tag over each head; one move = both do it. word = a big word that pops in over the scene ("FREE", "BRO?", "3 AM"), empty = none. props (; between them, B: = avatar B's): sign, bubble, think, question, exclaim, screen, coin, robot, crate, trophy, zzz. sign=TEXT (a sign held over the head), bubble=text (a chat bubble over the head: what that avatar says, never read out), think=text (a thought bubble), question / exclaim (a big ? or ! over the head), coin (a spinning coin beside the avatar), robot (a little helper robot hovering beside it, for "the AI does it"), crate, trophy (on the ground next to the avatar, or between the two), zzz. screen=second shows the screen recording (video field) on a big panel over the scene from that second, "screen=12.5 @0.7,0.3 x2" zoomed on a point: use it for real app footage people must read (point + screen = the avatar points up at it). Flags: cam=close (on the one talking) / cam=a / cam=b / cam=wide / cam=low (from below, looking up: the big moment) / cam=far (small avatar, big world: openers and walking), orbit (the camera circles slowly), push (slow push-in), win or win=a / win=b (that avatar wins: a burst behind it and its name lights up), who=b (avatar B speaks), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- names (text, default ""): Name tags. The name over each head: "Me;My PC" for two avatars, or one name. Empty = none. A ; here, or a "moveA/moveB" beat, puts two avatars on stage.
- avatar (text, default "skin=tan;shirt=#F97316;pants=#1F2937;hair=swoop:#2B1B10;print=bolt"): Avatar. What avatar A looks like, ; between the parts: skin=light|tan|brown|dark (or #RRGGBB), shirt=#RRGGBB, pants=#RRGGBB, hair=none|short|swoop|long|spiky with its colour after a colon (hair=swoop:#2B1B10), hat=none|cap|beanie|crown|tophat|headphones (hat=cap:#F97316), print=none|stripe|star|bolt (on the shirt), wear=shades+backpack+cape (any of them, + between). Keep one look per series so the account is recognisable.
- avatar_b (text, default "skin=brown;shirt=#22B8A6;pants=#111827;hair=short:#15121C;hat=headphones:#EDEDF2"): Second avatar. Avatar B (two-avatar reels), written the same way.
- set (select baseplate|park|obby|city, default "baseplate"): World. baseplate = a studded grey plate with a few big coloured blocks; park = grass, blocky trees, a path and a bench; obby = a rainbow path over lava with floating platforms; city = a pavement, buildings and a road.
- time (select day|sunset|night, default "day"): Time of day. day, sunset, or night (stars, lit windows).
- highlight (select yellow|green|orange|red|cyan|white|accent, default "yellow"): Highlight colour. The big word, the spoken word in the captions, signs, the winner's burst and name.
- captions (select words|line|title|off, default "words"): Captions. words = 1-3 words at a time popping in as they are said; line = the whole line, the word being said lit up; title = the caption as plain text at the top (wordless skits and dances); off = none.
- video (file, default ""): Screen recording. The recording a screen prop shows (record_screen or a tool's bundled recording).
- gap (number 0..1.5, default "0.15"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.5"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "goofy"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.3"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3"): Reading speed (words/s). How fast the captions go when there is no voice.
- loop (toggle, default "true"): Loop back to the opening. The last beat runs back into the first (no end card).
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"slides"# => r##"Scene "slides" (Slideshow): Slides to swipe through: a cover with the hook, one point per slide (text, a picture, or a frame of a screen recording), a closing slide. render_slides saves them as pictures for a photo post (an Instagram carousel, a TikTok photo post, Threads, Facebook, X); render_reel makes the same slides a video with music.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Slides. One slide per line: seconds | title | kind | a | b | say | flags. seconds = how long it shows in the video version. *word* = highlight colour. Kinds: text (a = a small caps line above the title, like "STEP 1" or the topic; b = the text under it; " / " between parts makes a list) · image (a = a picture file; b = the text under it) · screen (one frame of the screen recording in the video field: a = its second; b = the text under it). A picture or a frame can show only a part of itself, so the panel that matters reads on a phone: after the file or the second, "@0.7,0.3 x2" = 2x around that point, or "@0.05,0.2,0.4,0.7" = that area (x,y of its top-left corner, then its width and height), all as fractions of the frame · photo (the TikTok photo-slideshow look: a = a picture file that fills the whole slide, the title written on it the way TikTok's own text looks, b = a smaller line under it; flags: pos=30 puts the text 30% down the slide (default 50), style=outline / shadow / plain / box for this slide, and to make the picture your own: "@..." crop, flip (mirrored), bw, warm, cool, grain, dim=0.3 (darker, 0-0.8), blur=8) · end (the closing slide: a = a button-like word such as "Save it", b = a line under it; the logo shows above when the reel has one). The first slide is the cover: its title is drawn biggest and is what people see in the feed, so it carries the hook. Flag over = the picture fills the whole slide with the text on top (image and screen slides). Keep each slide to one idea: a title of 2-8 words and at most 3 short lines. say = what the voice reads on that slide when voice-over is on (default: the title). Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- look (select dark|light|color, default "dark"): Look. dark = white text on near-black with the accent glow; light = dark text on off-white; color = white text on the accent colour.
- font (select bold|brand, default "bold"): Lettering. bold = a heavy round sans, the way text reads on TikTok and Instagram; brand = the squarer brand face.
- align (select left|center, default "left"): Text
- text_style (select outline|shadow|plain|box, default "outline"): Text on photos. How the words sit on photo slides, like TikTok's own text: outline = a dark edge around each letter; shadow = a soft shadow; plain = nothing; box = each line on a solid label.
- text_color (text, default "#FFFFFF"): Photo text colour. The colour of the words on photo slides (hex). With box it is the label's colour.
- text_size (select small|medium|large, default "medium"): Photo text size
- footer (text, default ""): Footer. A small line at the bottom of every slide: the account's handle ("@name"), so a slide that gets sent around still says whose it is.
- counter (toggle, default "true"): Slide numbers. "2/6" in the bottom corner.
- video (file, default ""): Screen recording. The recording screen slides take their frame from (record_screen makes one; the user's brand profile names a tool's bundled one).
- voiceover (toggle, default "false"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.4"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "lofi"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.5"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- loop (toggle, default "true"): Loop. The video version replays from the cover (no end card: the closing slide is the end).
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"##,
        r#"duo"# => r##"Scene "duo" (Ask the AI): Two low-poly 3D characters in a small room: a person asks, the AI character answers. A full-screen cold open (the claim, the question, "three parts"), then a board comes down over the top half with the parts as tabs and one animated diagram per line while the two keep talking underneath. Ends on a send-this card.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | line | visual | a | b | say | flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). Who talks: the AI character, unless the flag who=a makes it the asker's line. With a second voice (asker_voice, which the hub fills in when the user has two voices) the asker's lines are spoken in it: write them to be heard, a short question or a full sentence, seconds 1. Without one they are speech bubbles and are not read out: 2-6 words, about 1.5 seconds. The reel opens full screen on the two of them (the cold open: the claim, the asker's question, the promise of the parts). The flag part=1 on a line brings the board down with part 1 open; part=2, part=3 move on (the parts field names the tabs). full = this line is full screen again (a reaction, the last exchange). visual = what the board shows from this line on, kept by the lines after it until one names a new visual: any of the story preset's diagrams with the same a and b (title, number, steps, bars, card, stamp, chart, flow, wallet, coin, dots, follow, poll, lag, screen = the screen recording in the video field from second a) or none. On a full-screen line: chip (a = a big word or number, b = a small tag under it; a card in the top corner that stays for the rest of the cold open) or none. The last line: visual end (line = the "send this to..." sentence, a = the next step such as "Comment *GUIDE* for the steps" or the link, b = a small line). Other flags: cam=wide / cam=a / cam=b (full-screen lines: default wide on the first, then on whoever talks), act=<move> for the one talking (talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- parts (text, default "What it is;How to turn it off;Does it matter?"): Parts. The board's tabs, ; between them (two to four, three reads best). The last one is the honest check: "Is it real?", "Does it matter?", "What it costs".
- board_title (text, default "THE AIM FIX"): Board title. Small caps line in the board's corner: the episode's name.
- set (select studio|diner|terminal, default "studio"): Room. studio = a warm podcast desk with a slat wall; diner = a night booth with a neon window; terminal = a dark room lit by green screens.
- sign (text, default "ASK the mascot"): Wall sign. The glowing sign on the wall: the series' name, two or three words.
- char_name (text, default "the mascot"): AI character name
- char_color (text, default "#8B5CF6"): AI character colour. Body colour as #RRGGBB (the brand colour).
- asker_color (text, default "#2F6F6A"): Asker's hoodie. #RRGGBB
- asker_skin (select light|tan|brown|dark, default "brown"): Asker's skin
- asker_voice (text, default ""): Asker's voice. A second voice, for the asker's lines only ("el:<voice id>" or the voice's name; the same kind of voice as the reel's). A new reel gets the user's other voice by itself: leave it alone. "none" = no second voice.
- asker_speaks (toggle, default "false"): Asker speaks. Only without a second voice. Off = the asker's lines are speech bubbles and only the AI character is heard. On = the reel's voice reads them too.
- captions (select line|words|off, default "line"): Captions. line = a few words at a time with the word being said lit up; words = one to three words popping in.
- highlight (select yellow|accent|green|white, default "yellow"): Highlight colour. The word being said, the open tab and *marked* words.
- video (file, default ""): Screen recording. The recording screen lines show on the board (record_screen makes one; the user's brand profile names a tool's bundled one).
- gap (number 0..1.5, default "0.12"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.4"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "lofi"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.3"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3"): Reading speed (words/s). How fast the captions go when there is no voice.
- card_by (text, default ""): Card maker line. Small line under the product name on card lines.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"##,
        r#"morph"# => r#"Scene "morph" (UI motion): One rounded shape morphs through 8 to 12 app states (a button, a toggle, a loader, a notification, a player, a chart, the app's own screen, the logo) with a springy, overshooting move on every change and a cursor that clicks it just before, all cut to the beat of the music. Wordless, loops.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): States. One UI state per row: seconds | label | state | a | b | say | flags. The one shape on screen becomes each state in turn, with a springy morph, and the cursor clicks it just before every change. seconds: keep to the beat. At 120 BPM a beat is 0.5 s, so 1 (two beats) for most states, 0.5 for a quick one, 1.5 or 2 to let one breathe; 8 to 12 states in all. label = a small line under the shape naming what it is ("Dark mode", "Upload"), empty = none (*word* = the accent colour). States and what a and b are: button (a = its text) · pill (a = a short tag, "New") · toggle (switches on) · checkbox (ticks) · slider (a = where it ends, 0-100) · loader (a spinner) · progress (a = where it fills to, 0-100) · search (a = what gets typed) · input (a = what gets typed, b = the field's name, "Email") · notify (a notification: a = title, b = the message) · panel (a card: a = title, b = the line under it) · player (a = the track, b = the artist) · graph (a = the values, "3,5,4,8,12", drawn as a line) · message (a chat bubble: a = the text) · avatar (a = initials) · tabs (a = "Home;Search;Profile", b = the tab it moves to, 1-3) · icon (an app icon: a = one letter or a short word) · window (the screen recording in the video field: a = its start second) · logo (the logo field's picture, or the brand's) · word (a = one big word). Flags: fill=accent / fill=surface / fill=ink / fill=<6 hex digits> (the shape's colour for this state; buttons, pills, icons and logos are accent by default, the rest the surface colour), noclick (changes without a click), and the effects. say = a voice line, only with voice-over on (it is off by default: these are music only). Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- title (text, default ""): Title. An optional line at the top for the whole reel ("one button, *ten* jobs"). *word* = the accent colour. Most of these run with none.
- look (select dark|light, default "dark"): Look. dark = a near-black stage with a white shape; light = a pale grey stage with a white shape.
- cursor (toggle, default "true"): Cursor. The pointer that clicks every change.
- counter (toggle, default "false"): State numbers. "03 / 10" under the shape.
- bpm (number 60..180, default "120"): Tempo (BPM). The music's tempo; the shape breathes on every beat. Keep each state a whole number of beats (at 120: 0.5, 1, 1.5, 2 s).
- video (file, default ""): Screen recording. What a window state shows (record_screen or a tool's bundled recording).
- voiceover (toggle, default "false"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.55"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "pulse"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.75"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- loop (toggle, default "true"): Loop. The last state morphs back into the first, so it replays with no seam (no end card).
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"lecture"# => r##"Scene "lecture" (Lecture): A one-minute lesson: the brand's character talks in the bottom-right corner like a teacher while a board over the rest of the frame builds the lesson, a title, steps, a number or a stamp landing on the exact word that names it. Captions between the board and the teacher.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | line | visual | a | b | say | flags. line = the caption and what the teacher says (*word* = highlight; say = something else to read, - = silent). visual = what lands on the board with this line, and stays there under the lines after it until one brings a new one: any of the story preset's diagrams with the same a and b (title, number, steps, bars, card, stamp, chart, flow, wallet, coin, dots, follow, poll, lag, screen = the screen recording in the video field from second a) or none (keep what is up). Say each idea out loud before or as it lands, never after. at=<word> makes the card land on that word of the line instead of at its start ("at=acceleration", the word as written, no spaces); the board keeps the last card until then. clear = the board empties (a new section). The last line: visual end (line = the closing sentence, a = the next step such as "Follow for *part two*", b = a small line). Other flags: act=<move> for the teacher (talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh; default: present when a card lands, talk otherwise), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- topic (text, default "MOUSE SETTINGS 101"): Lesson name. Small caps line in the board's corner: the lesson or the series ("PC BASICS #4").
- board (select paper|dark|chalk, default "paper"): Board. paper = a cream page with faint rules (dark ink); dark = a slate board; chalk = a green chalkboard.
- art (select cartoon|3d, default "cartoon"): Teacher. How the character is drawn: cartoon (flat toon shading) or 3d (soft lighting).
- char_name (text, default "the mascot"): Name tag. The teacher's name under them. Empty = none.
- char_color (text, default "#8B5CF6"): Teacher colour. Body colour as #RRGGBB (the brand colour).
- highlight (select yellow|green|orange|accent, default "yellow"): Highlight colour. The word being said, the lesson name and *marked* words.
- captions (select line|words|off, default "line"): Captions. line = a few words at a time with the word being said lit up; words = one to three words popping in.
- video (file, default ""): Screen recording. The recording screen lines show on the board (record_screen makes one; the user's brand profile names a tool's bundled one).
- gap (number 0..1.5, default "0.12"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.4"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "lofi"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.25"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3"): Reading speed (words/s). How fast the captions go when there is no voice.
- card_by (text, default ""): Card maker line. Small line under the product name on card lines.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"##,
        r#"space"# => r#"Scene "space" (Space what if): A "what if" explainer in flat, bright space scenes drawn in code: a turning Earth, the Sun blinking out, planets side by side at their real sizes, an orbit, an impact, a black hole, a counting clock, with a small astronaut mascot and narration timed to the word.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One scene per row: seconds | line | scene | a | b | say | flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). A new scene every line or two, a cut on a new idea, 25-40 s in all. Scenes and what a and b are: title (a = the question, big, "What if the Sun *vanished*?"; b = a small line) · earth (a = normal, dark = no sunlight, only city lights, ice = frozen over, hot = scorched; b = a label) · sun (a = normal, gone = it blinks out during the line, giant = a red giant) · moon (b = a label) · planet (a = mercury, venus, mars, jupiter, saturn, uranus, neptune or pluto; b = a label) · orbit (Earth going round the Sun; a = gone = the Sun vanishes halfway and the Earth flies off in a straight line) · impact (an asteroid hits the Earth; a = a label for the rock, "10 km") · blackhole (a = a label) · compare (bodies side by side at their real sizes: a = "earth;jupiter" or "moon;earth;mars", up to 4; b = a caption under them) · number (a = a big number or amount, it counts up; b = what it is) · clock (a timer counting: a = from, b = to, "0:00" and "8:20") · surface (the astronaut standing on a planet: a = day, night, ice or mars) · astronaut (the mascot full size: a = wave, point, shock or float). Flags: cam=close (push in on the scene), cam=far (pull back), cam=drift (slide sideways), astro (the astronaut floats in front of this scene), pause=0.6, speed=0.95, and the effects. Every fact and number said is real and checked; the scenes are drawings, not to scale unless the scene is compare. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- sky (select navy|purple|black, default "navy"): Sky. The space behind every scene: navy, purple or near black, with stars and two soft clouds in the brand colours.
- highlight (select yellow|orange|cyan|white|accent, default "yellow"): Highlight colour. The word being said, *marked* words and the big numbers.
- mascot (select on|off, default "on"): Astronaut. on = the astronaut floats small in the corner of most scenes (the astro flag brings it in front, bigger).
- captions (select words|line|off, default "words"): Captions. words = one to three words popping in; line = a few words at a time with the word being said lit up.
- gap (number 0..1.5, default "0.1"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.45"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "ambient"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.3"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "2.8"): Reading speed (words/s). How fast the captions go when there is no voice.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"cutaway"# => r#"Scene "cutaway" (Backyard cutaway): A block of ground cut open like a cake, a house on top, turning slowly in 3D. Each line builds one thing (a pool, a basement, a bunker, a tunnel, a well), dug out on the cut face or standing on the lawn, and it stays, so the yard fills up. A tag on the newest build and a running total of what it all cost.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One build per row: seconds | line | build | label | cost | say | flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). Every build stays in the yard for the rest of the reel. Builds: house (the house on top; the house field puts it there from the start) · basement (a room under the house) · pool (a swimming pool, cut in half on the face) · pond · well (a stone well, its shaft down to the water) · pipe (a water main across the face) · cable (a power line under the lawn) · septic (a septic tank) · tunnel (a tunnel along the bottom, lit) · bunker (a room deep down, with a hatch and a ladder) · cave (a natural cave in the rock) · tree (a tree, its roots on the face) · garden (raised beds) · water (the water table: the rock goes wet at the bottom) · none (no new build: talk over what is there). label = a tag that points at the build ("3 m deep", "Bunker"); cost = what it costs, added to the running total in the corner ("$45,000"; empty = no total). Flags: cam=close (the camera moves in on this build), cam=top (from above), cam=front (straight at the cut face), cam=wide (back to the whole block), pause=0.6, speed=0.95, and the effects. Real prices and depths only, from a real source. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- house (select on|off, default "on"): House at the start. on = the house stands on the lawn from the first frame; off = an empty lawn (a house line builds it).
- sky (select day|dusk|night, default "day"): Sky. The sky behind the block; at night the windows light up.
- total_label (text, default "TOTAL SPENT"): Total label. The small line over the running total (shown once a line has a cost).
- highlight (select yellow|orange|green|white|accent, default "yellow"): Highlight colour. The word being said, the tags and the total.
- captions (select words|line|off, default "words"): Captions. words = one to three words popping in; line = a few words at a time with the word being said lit up.
- gap (number 0..1.5, default "0.1"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.5"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "ambient"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.28"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "2.8"): Reading speed (words/s). How fast the captions go when there is no voice.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "2.4"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"diorama"# => r#"Scene "diorama" (3D diorama): The backyard cutaway look for any story: a block of ground floats in the sky and turns slowly in 3D, on any scene base (a yard, a city block, a farm, a desert, a beach, snow, the moon, a clean studio stand). Each line adds pieces that stay (a garage, a shop, a tower, cars, people, servers, a rocket), takes some away, or makes something happen (mow the lawn, rain, snow, a storm, a fire, a flood, years passing as it all weathers and crumbles). Underground builds cut the front open. A tag on what each line added and a counter in the corner.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | line | things | label | number | say | flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). things = what this line adds, takes away or makes happen, joined with + ("shop+person*2", "-car", "tower+crane", "mow"); pieces stay for the rest of the reel. Pieces: buildings house, cabin, mansion, shop, office, tower, factory, warehouse, barn, castle, tent, shed, garage, stand · nature tree, pine, palm, bush, rock, flowers, cactus, crops, hay, volcano · vehicles car, truck, tractor, boat, rocket, van · things fence, mailbox, lamp, bench, sign, statue, fountain, flag, campfire, solar, windmill, dish, server, desk, coins, gold, chest, grill, swing, trampoline, hottub, crane, billboard, atm, money · living person, crowd, dog, cow, robot. tree*3 adds three, -tree takes the newest one away, -all clears every piece. Buildings go up floor by floor; cars, vans, trucks and tractors drive in from the edge (and drive off when taken away); people and animals wander; money = a pile of cash that grows and shrinks with the counter; volcano = a volcano (erupt makes it go off). Underground (cuts the front face open, like the backyard cutaway): basement, pool, pond, well, pipe, cable, septic, tunnel, bunker, cave, water. Actions: mow (a mower cuts the long grass in stripes), rain, snow (the ground and roofs go white), storm (rain + lightning), fire (the newest building, or on=<piece>, burns and is left charred), flood (water rises over the ground), drain (it goes down), grow (plants grow big), clear (snow, water and scorch marks go; a burnt building stays charred), night / day, launch (the rocket lifts off and flies away; "rocket+launch" on one line works), quake (the block shakes, the ground cracks, buildings are left leaning), tornado (crosses the block: people, cars and loose things go up with it, roofs come off), meteor (falls on on=<piece> or the newest building: a flash, a blast, a crater), erupt (the newest volcano, or on=volcano: lava down the sides, rocks, a smoke column), tsunami (a wave sweeps the block from the back, washes away people, cars and loose things, and leaves it flooded until drain). none = nothing new: talk over what is there. label = a tag that points at what this line added ("HQ", "Year 1"); with nothing new it is a title across the top ("100 YEARS LATER"). number = the counter in the corner: with Counter total it adds up ("$45,000", "+12 staff"), with Counter show it shows this line's value and counts to it ("2126", "1,000,000"). Flags: age=100 (years passed: paint fades, metal rusts, roofs fall in, buildings crumble to grassy mounds and a forest takes over by age=10000; people leave), season=winter/autumn/spring/summer, sky=day/dusk/night, grass=long/short, at=left/right/back/front/center (where this line's pieces go), on=<piece> (what fire, meteor, launch or erupt hits), text=ACME_HQ (the words on the signs, billboards, shop fronts, offices and towers this line adds; _ is a space), block=1 / block=2 (with Blocks two: which block the line is about; a line without one changes both), cam=close (moves in on what this line added), cam=top, cam=low, cam=front (straight at the cut face), cam=orbit (swings round), cam=wide, pause=0.6, speed=0.95, and the effects. Fields: Blocks two puts two blocks one over the other (before / after, us / them), each with its own name, weather, counter and camera; Sign text puts words on every sign and billboard. Real numbers only, from a real source. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- set (select yard|park|farm|city|desert|beach|snow|forest|moon|studio, default "city"): Scene. The ground the block is made of: yard, park, farm, city (paving and a road), desert, beach (sand and sea), snow, forest, moon (in space), studio (a clean stand for single objects).
- sky (select day|dusk|night, default "day"): Sky. The sky it starts with; a line with sky=... or night / day changes it. At night the windows and lamps light up.
- season (select summer|spring|autumn|winter, default "summer"): Season. The season it starts in (winter = snow on the ground and roofs, bare trees); a line with season=... changes it.
- grass (select short|long, default "short"): Grass. long = tall grass from the start (for a mow line); grass scenes only.
- counter (select show|total|off, default "show"): Counter. show = the corner shows each line's number and counts up to it (a year, a team size, users); total = the numbers add up (costs); off = no counter.
- counter_label (text, default "TEAM"): Counter label. The small line over the counter (YEAR, TOTAL SPENT, USERS...).
- blocks (select one|two, default "one"): Blocks. two = two blocks, one over the other (before / after, us / them): a line with block=1 or block=2 changes only that one, a line without changes both. Each has its own weather, camera and counter.
- block1 (text, default ""): Top block name. With two blocks: the name on the top one (BEFORE, US, 2010).
- block2 (text, default ""): Bottom block name. With two blocks: the name on the bottom one (AFTER, THEM, 2025).
- sign_text (text, default ""): Sign text. Words on every sign and billboard (a line with text=... sets its own, and puts words on shop fronts, offices and towers too).
- highlight (select yellow|orange|green|white|accent, default "yellow"): Highlight colour. The word being said, the tags and the counter.
- captions (select words|line|off, default "words"): Captions. words = one to three words popping in; line = a few words at a time with the word being said lit up.
- gap (number 0..1.5, default "0.1"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.5"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "ambient"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.28"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "2.8"): Reading speed (words/s). How fast the captions go when there is no voice.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"ps2"# => r#"Scene "ps2" (PS2 cutscene): Two or three of our own low-poly 3D characters act a short skit in a small set (a cafe terrace, an office, a street, a living room, a party, a bar, a garage), cut like an old console cutscene: a hard cut to a new shot every line, console subtitles, a small label over the shot, a soft low-resolution picture with scanlines.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | subtitle | move | top label | props | say | flags. subtitle = what the speaker says, shown as a console-style subtitle (and read by the voice when there is one). move = what the speaker does: idle, talk, laugh, shock, shrug, point, facepalm, cross, drink, nod, angry, sad, smirk, wave, think, phone; or one move per cast member, "talk/cross" (A talks, B crosses arms), "laugh/facepalm/idle" for three. top label = a small black label over the shot ("2:14 AM", "RAN INTO MY EX", "1 YEAR LATER"), empty = none. props (; between them, B: / C: = that person's): cup, phone, glass (in the hand). Flags: who=a|b|c (who speaks, default a), shot=two|close|ots|wide|low|group (two = both in frame, close = the speaker's face, ots = over the listener's shoulder, wide = the whole set, low = looking up at the speaker, group = all three; empty = the next shot in a natural order, a hard cut every line), set=cafe|office|street|living|party|bar|garage (stays until the next set=), push (slow move in), night (from this line on), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- cast (text, default "jay;brad"): Cast. Who is in it, A;B(;C), from our own cast: jay, brad, mia, gus, kai, zoe, max, ava (jay = curly hair, grey tee; brad = slick blond hair, navy vest; mia = long blonde hair; gus = bald, beard, flannel; kai = red cap, hoodie; zoe = bun, glasses, coat; max = glasses, black hoodie; ava = long black hair, green tee). Keep one cast per series.
- set (select cafe|office|street|living|party|bar|garage, default "cafe"): Set. Where it starts; a line with set=... moves it.
- time (select day|evening|night, default "day"): Time of day. The light; a line with the night flag turns it to night from there on.
- look (select ps2|hd, default "ps2"): Picture. ps2 = rendered small and scaled up soft, with faint scanlines and grain (the console look); hd = sharp.
- captions (select subtitle|words|off, default "subtitle"): Captions. subtitle = the whole line as a console subtitle, low in the frame; words = one to three words popping in; off = none.
- gap (number 0..1.5, default "0.1"): Pause between lines (s)
- voiceover (toggle, default "false"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.3"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "lofi"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.45"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "2.6"): Reading speed (words/s). How fast the captions go when there is no voice.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"ink"# => r#"Scene "ink" (Ink cartoon): A narrated story acted out by our own caricature cast, drawn like hand-inked cels: thin warm-brown pen lines, flat colours, big lumpy heads with small crowded features, plaid and stubble ticks, layered sets the camera never stops moving through, whip-pans between places, a warm grainy print finish and yellow word captions.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | narration | acting | top label | props | say | flags. narration = what the narrator says (the captions and the voice). acting = what the cast does on this line: idle, talk, point, shock, anger, smug, joy, grief, think, shrug, hold, phone, fear, laugh, facepalm, dig; one move is for whoever the line is about (who=), or one per cast member, "talk/smug" (A talks, B is smug). Every line is acted out: change the move every line. top label = a small label over the shot ("2013", "3 YEARS LATER"), empty = none. props (; between them, B: / C: = that person's): cash, bag, coin, phone, letter, laptop, chart, keys, briefcase, drive, trashbag, shovel, gavel, burger, mug, bottle, trophy, card, goldbar, ring. Every thing the line names gets drawn: give it a prop. Flags: who=a|b|c (who the line is about, default a), shot=wide|two|mid|close|react|insert (wide = the whole set, two = everyone waist up, mid = the focus waist up, close = their face with the set blurred, react = the other one's face, insert = the first prop big; empty = the next shot in a natural cycle), set=road|street|room|office|bar|farm|court|bank|city|dump (a whip-pan to that place; stays until the next set=), day|dusk|night (the light from this line on), push (a slow move in), whip (a whip-pan even in the same place), solo (only whoever the line is about is in the picture), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- cast (text, default "bubba;vince"): Cast. Who is in it, A;B(;C), from our own cast: bubba, vince, dot, rico, gramps, lulu, tex, kev (bubba = huge, walrus moustache, plaid shirt; vince = thin, slick hair, pencil moustache, gold tooth, suit; dot = short, red bun, glasses; rico = big, cap, stubble, tank top, gold chain; gramps = short, white tufts, argyle vest; lulu = thin, blue bob, red jacket; tex = big, cowboy hat, mullet, denim; kev = bowl cut, glasses, striped hoodie). Pick builds that differ (one huge, one thin). A new story gets its own cast where it can.
- set (select road|street|room|office|bar|farm|court|bank|city|dump, default "road"): Set. Where it starts; a line with set=... whip-pans to another place.
- time (select day|dusk|night, default "dusk"): Light. The light it starts in; a line with day, dusk or night changes it from there on.
- palette (select sunset|neon|rust, default "sunset"): Colours. The locked colours of the whole video (one blue, one skin for the whole cast, one pale, two accents): sunset = cobalt, salmon, cream, gold, red; neon = periwinkle, hot pink, lilac, green, yellow; rust = cobalt, orange-red, cream, gold, green.
- look (select print|clean, default "print"): Finish. print = the old-cartoon print pass (warm tone, bloom, grain, lifted blacks, vignette); clean = the flat drawing.
- captions (select words|off, default "words"): Captions. words = 1-3 yellow words at a time, low in the frame.
- gap (number 0..1.5, default "0.05"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.35"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "lofi"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.35"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3.5"): Reading speed (words/s). How fast the captions go when there is no voice (the style runs about 3.5 words a second).
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"pixel"# => r#"Scene "pixel" (Pixel Theater): A story told like a little 16-bit game: our own white pixel cast acts every line in pixel places, the words type out in a game text box, choices pop up as a menu, a HUD counts coins and hearts, pixel title cards mark the turns and the last line types out alone on black.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | narration | move | top label | props | say | flags. narration = what is said, typed out in the game text box (and read by the voice when there is one). move = what the cast does: idle, talk, walk, run, jump, shock, happy, sad, think, point, sit, type, phone, fall, dance, sleep; one move for whoever the line is about (who=), or one each, "talk/sad". A new move every line. top label = a small pixel label over the scene ("2013", "DAY 1"), empty = none. props (; between them, B: / C: = theirs): coin, cash, phone, letter, key, chest, heart, star, bag, laptop, chart, clock, gift, cup, pizza, trophy. Flags: who=a|b|c (who the line is about), shot=wide|close (empty = the hub picks), set=city|room|office|street|forest|desert|space|shop|bank|void (a block wipe to that place), day|night, title (the narration as a big pixel title card: "LEVEL 2", "GAME OVER", "3 YEARS LATER"), choice=sell/hold (a menu; the first one gets picked, _ for spaces: choice=keep_it/sell_it), coins=120 / hp=3 (the HUD from here on), rain, shake, solo (only whoever the line is about), end (the last line typed alone on black), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- cast (text, default "pip;tok"): Cast. Who is in it, A;B(;C), from our own pixel cast: pip, mo, ivy, zed, tok, lux (pip = red cap; mo = blue scarf, tall; ivy = pink bow, short; zed = yellow tie and glasses, tallest; tok = green headphones; lux = orange spikes). A new story gets its own cast where it can.
- set (select city|room|office|street|forest|desert|space|shop|bank|void, default "room"): Place. Where it starts; a line with set=... changes place with a block wipe.
- time (select day|night, default "night"): Light. The light it starts in; a line with day or night changes it from there on.
- captions (select box|off, default "box"): Text box. box = the words type out in a game text box at the bottom.
- gap (number 0..1.5, default "0.1"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.4"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "pulse"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.35"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3"): Reading speed (words/s). How fast the captions go when there is no voice.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"hose"# => r#"Scene "hose" (Rubber hose): A story told like a 1930s ink-and-paint cartoon: our own bean-bodied cast with bendy hose arms, white gloves, big shoes and pie-cut eyes acts every line, the whole world bounces on the beat, the picture is old film (grain, flicker, dust, scratches), places change with an iris and turns get an art-deco title card.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | narration | move | top label | props | say | flags. narration = what the narrator says (the captions, and the voice when there is one). move = what the cast does: idle, talk, walk, run, jump, shock, happy, sad, anger, think, point, laugh, whistle, sneak, fall, dance, shrug; one move for whoever the line is about (who=), or one each, "talk/shock". A new move every line. top label = a small sign over the scene ("1929", "MONDAY"), empty = none. props (; between them, B: / C: = theirs): cash, coin, bag, letter, phone, key, pie, bomb, anvil, umbrella, clock, paper, cup, flower, safe, ticker. Flags: who=a|b|c, shot=wide|close (empty = the hub picks), set=street|house|park|farm|city|bank|stage|sea|office (an iris closes and opens on that place), day|night, title (the narration as an art-deco title card: "MEANWHILE", "THE NEXT DAY"), rain, shake, solo (only whoever the line is about), end (the last line, then the iris closes), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- cast (text, default "otto;gus"): Cast. Who is in it, A;B(;C), from our own cast: bert, mabel, gus, skip, otto, pearl (bert = bowler hat; mabel = flower, polka dots, short; gus = big, sailor cap, stripes; skip = small, propeller beanie; otto = tall and thin, top hat, long nose; pearl = curls, stripes). Pick builds that differ.
- set (select street|house|park|farm|city|bank|stage|sea|office, default "street"): Place. Where it starts; a line with set=... irises to another place.
- time (select day|night, default "day"): Light. The light it starts in; a line with day or night changes it from there on.
- film (select mono|sepia|twostrip, default "mono"): Film. mono = black and white; sepia = warm brown; twostrip = the early two-colour look (orange and teal).
- captions (select words|off, default "words"): Captions. words = 2-3 words at a time in a heavy old serif.
- gap (number 0..1.5, default "0.05"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.4"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "goofy"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.35"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3.3"): Reading speed (words/s). How fast the captions go when there is no voice.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        r#"tv"# => r#"Scene "tv" (Retro TV): A story played on an old CRT set: our own cast are glowing phosphor figures drawn in light on a dark screen, the places are glowing line art, the picture has scanlines, bloom, a rolling hum bar and curved corners, places change with static and a channel number, and the last line ends with the set switching off.
Fields (set only the ones to change; every unset field keeps its default):
- beats (lines): Lines. One line per row: seconds | narration | move | top label | props | say | flags. narration = what is said (the glowing captions, and the voice when there is one). move = what the cast does: idle, talk, walk, run, jump, shock, happy, sad, think, point, sit, type, phone, wave, shrug, fall, dance; one move for whoever the line is about (who=), or one each, "talk/shock". A new move every line. top label = the on-screen label in the corner ("2013", "LIVE", "DAY 3"), empty = none. props (; between them, B: / C: = theirs): coin, cash, phone, letter, laptop, chart, clock, key, bag, heart, star, cup, card, lock, bulb; chart- = a chart going down. Flags: who=a|b|c, shot=wide|close (empty = the hub picks), set=city|room|road|desert|space|office|ocean|mountains|studio (static and a new channel number; ch=7 picks the number), title (the narration as a big on-screen title: "PART 2", "SIGNAL LOST"), static (a burst of static on a line), rain, shake, solo (only whoever the line is about), end (the last line, then the set switches off), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.
- cast (text, default "rex;ada"): Cast. Who is in it, A;B(;C), from our own glowing cast: neo, vee, rex, ada, max, kai (neo = cap, cyan; vee = ponytail, pink; rex = glasses, green, tall; ada = bun, amber, short; max = hat, orange; kai = headphones, violet). Colours show on the colour screen; one-colour screens draw everyone in the one glow.
- set (select city|room|road|desert|space|office|ocean|mountains|studio, default "city"): Place. Where it starts; a line with set=... changes channel (static and a channel number).
- phosphor (select green|amber|cyan|color, default "color"): Screen. color = each figure in its own colour on a blue set; green, amber or cyan = a one-colour monitor.
- captions (select words|off, default "words"): Captions. words = the words type out in glowing capitals, a few at a time.
- gap (number 0..1.5, default "0.1"): Pause between lines (s)
- voiceover (toggle, default "true"): Voice-over. On-device AI voice (Kokoro). Generated on preview and render.
- voice (select am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "am_michael"): Voice. One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then.
- voice_speed (number 0.7..1.5, default "1.2"): Voice speed
- voice_pitch (number -3..3, default "0"): Voice pitch. Semitones: below 0 is deeper, above 0 is higher.
- voice_warmth (number -6..6, default "0"): Voice warmth. More or less low end, in dB.
- voice_clarity (number -6..6, default "0"): Voice clarity. More or less high end, in dB.
- voice_blend (select none|am_michael|am_onyx|am_fenrir|am_puck|am_echo|am_eric|am_liam|am_adam|af_heart|af_bella|af_nicole|af_sarah|af_nova|af_sky|af_jessica|af_river|af_aoede|af_kore|af_alloy|bm_george|bm_daniel|bm_lewis|bm_fable|bf_emma|bf_isabella|bf_alice|bf_lily, default "none"): Blend with. A second voice mixed into the first (still one voice for the whole reel).
- voice_blend_amount (number 0..0.9, default "0"): Blend amount. Share of the second voice: 0.3 = 30%.
- voice_volume (number 0..1.5, default "1"): Voice volume
- sfx (toggle, default "true"): Sound effects. Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.
- sfx_volume (number 0..1, default "0.35"): Effects volume
- ambience (select auto|off, default "auto"): Place sound. auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.
- bed (select none|lofi|ambient|pulse|phonk|goofy|creepy, default "ambient"): Background music. Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.
- bed_volume (number 0..1, default "0.35"): Music level. Level in the gaps between lines; it drops to about 40% of this while someone talks.
- wps (number 1.5..8, default "3"): Reading speed (words/s). How fast the captions go when there is no voice.
- accent (select brand|green|gold|cyan|red, default "acme"): Accent. Highlight colour. brand = the brand gradient; green reads as "trading".
- logo (file, default ""): Logo. Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.
- cta (text, default ""): End card title
- cta_sub (text, default "link in bio"): End card line
- cta_seconds (number 0..6, default "0"): End card seconds. 0 = no end card
- disclaimer (text, default ""): Footer disclaimer. Small print on every frame, e.g. "Not financial advice."
- music (file, default ""): Music. Optional audio file, trimmed to the reel and faded out.
- music_volume (number 0..1, default "0.8"): Music volume"#,
        _ => "",
    }
}

/// The general writing rules every style builds on: hooks, voice, pacing, sound, the art style
/// test and the voice test.
pub const WRITING_PLAYBOOK: &str = r#"PHANTOM WRITING PLAYBOOK
These are rules, not suggestions. Every style builds on them; a style's own rules win where they say more.

THE MAIN FORMAT: THE STORY REEL
One fresh, specific story, told in beats, with receipts: a real event or data story (from the last 1-3 days when possible), told beat by beat with exact numbers and sources, ending on the lesson. When the user set a brand, the lesson is the bridge to it; the product is never the hook. Check every fact against a primary source and name the source in the caption. If a number cannot be sourced, cut it.
Story beats (45-55 s, about 8-12 beats):
1. Poster + dateline (0-1.5 s): the hero visual plus a TOPIC · DATE · SOURCE kicker. The first words appear by about 0.5 s.
2. Hook line (by 1.5 s): a named actor, a strange action, a number. "X did Y. Z minutes later, N."
3. Twist (about 3-6 s): the reversal.
4. Receipts (6-40 s): one fact per beat, each with its own visual (chart spike, big number, card, flow diagram, step list). Timestamps and sources on screen.
5. Payoff (the last 20-30%): what it means, the lesson.
6. Bridge (one line, only when the user set a brand): what their product does about it, plainly, no promises.
7. Loop: the last frame returns to the opening. No hard end card; the call to action goes in the caption and on the last beat as one line.
Formats and scenes come filled with example content: replace every example line and number with real, sourced content. The reddit, greentext, meme and dumb styles are made-up stories and jokes on purpose; the stickman, blocky-avatar, survival, what-if, cutaway, diorama and PS2 cutscene scenes are made up, but the facts, prices and numbers in them are not.

HOOKS
Hooks decide whether anything else gets watched. Most viewers decide inside two seconds. Every reel opens in ONE named hook style (pass it as hook_style):
- outcome (Result first): Frame 0 is the finished result, already happening on screen; the line says what the viewer is looking at. Explain how afterwards. Pattern: [The result, as a plain fact about the viewer's own thing]. [The detail that makes it strange].
- pain (Their problem): Name a problem the viewer has right now, in the words they would use, then promise the cause or the fix. Pattern: Your [thing] [does the annoying thing]. [It is not what you think / here is why].
- mistake (Stop doing this): Call out something the viewer is doing that hurts them. The video shows what it costs and what to do instead. Pattern: Stop [common habit]. [What it really does].
- gap (Curiosity gap): Say that something exists and hold back what it is. The answer comes late, and it has to be worth the wait. Pattern: [Familiar thing] has [a hidden thing]. [A hint at which one matters most].
- callout (Call the viewer out): Name the exact viewer (a game, a job, a device), then ask the question they cannot answer. Pattern: [Exact group]: why [odd thing they all put up with]?
- myth (Everyone is wrong): A belief the viewer holds, then the flip, in one breath. The video proves it. Pattern: [Popular belief]. [It is wrong / it is the other way round].
- test (Real test): A test that was really run, with its numbers: what was tried, on how many, for how long. The result comes at the end. Never invent one. Pattern: I [gave / ran / tried] [exact thing] [exact count or time]. [Tease the result].
- number (Counted list): A number and a promise, with one item flagged as the surprise so people stay for it. Pattern: [N] [things] [the viewer wants]. [Number N is the one nobody knows].
The test style needs a test that really happened; if it did not, pick another style.
Rules for every opening:
1. Three things land together in the first second: the picture (frame 0 already shows the result or the problem, and it moves), the words on screen (7 or fewer, the biggest thing in the frame), and the spoken line (starts at 0s, done by about 2.5s).
2. The viewer or the result is the subject, never the product. No product or brand name in the first beat, on screen, spoken or in the small line at the top.
3. Open a loop the video closes: the first line makes a promise that a later beat pays off. A first line that finishes its own thought gives nobody a reason to stay.
4. Specific beats general: a named game, device, app, number or time. If the line would work unchanged for a competitor, rewrite it.
5. True: no invented tests, comments, numbers or reactions, and nothing the product does not do.
6. The second beat keeps the promise moving (the cause, the first proof, the first step). It is never a logo, a product name or a feature list.
7. Write five openings in five different styles before picking one. Say each out loud: if it takes longer than one breath, cut it.
What weak hooks look like: the product name first; a finished thought ("Ten wins in a row. Then one trade."); a feature as the opener; a label at the top of frame 0 that names the product; a slow first beat (three seconds of one sentence over a title card).
Rotate the hook styles: do not use the same style twice in a row on one platform while the hook style test is running. Judge a hook by how many people stayed (viewed vs swiped away, skip rate, average watch time), not by views alone. For a direct test, make 2-4 versions that differ only in the opening and post each as its own trial.

VOICE AND WRITING
Write for the ear: short sentences, one idea each; lines of 3-9 words read best. Write numbers as words in what the voice says. Say every opening out loud: if it takes more than one breath, cut it.
One voice per reel. Leave the voice fields alone unless the user asks; new reels start with the user's default voice.
Specific beats general: a named game, device, app, number or time. True: no invented tests, comments, numbers or reactions, and nothing the product does not do. No profit claims, win rates as a pitch or a "proven edge"; "Not financial advice." on anything about trading or markets, and paper trading and backtests labelled as such.
Leave out the tells of machine-written text in every line, post and caption: no em dashes, no "it's not X, it's Y", no stock AI words (delve, game-changer, landscape, seamless, deep dive, unlock, here's why), no bold or bullet marks, no emoji rows, and not the same opening as the last few posts.
Follow the account's tone (its account line; Styles page): clean = nothing a parent would mind, no swearing ("jerk", not "a-hole"); edgy = dark humour and mild swearing, strong words censored on screen and in the voice line ("f*ck" on screen, "freaking" read out); raw = swearing allowed, written and said as people say it. In every tone: no slurs, no sexual content, nothing about minors and sex or self-harm, no real violence shown, nothing that targets a real private person; those get accounts struck.

PACING AND PICTURE
- One visual per beat that literally shows the sentence: a chart for "spiked", a number for "$15M", a card for "posted", steps for "how it works".
- The headline appears word by word, the upcoming words dimmed, timed to the voice.
- Burned-in text, high contrast, inside the safe zone (the top 250 px and bottom 400 px of a vertical frame are platform UI).
- No frozen picture: the main picture never sits still for more than about 3 s (changing captions and slow zooms do not count). Fix any still stretch with an action, a prop coming in, a new shot, a reveal, or by splitting the line.
- Length: 45-55 s for stories, 20-35 s for lists and demos, under 90 s always. Short ones (up to 18 s) loop and get rewatched: make about every other reel 18 s or less until each length has been measured.
- End in a loop or a one-line call to action, not a long end card.
- Every video different (platforms cut reach for whole accounts whose videos look mass-produced): a new script with a real point, a new opening line and new scenes each time, never the same first line twice, and keep mixing styles.

SOUND
- Sound has a cause: every effect answers what made it, where, and why now (coins on the coins, a door when a door moves). Real recorded sounds are line flags; props and actions in the drawn styles get theirs on their own, and each place gets its own quiet background sound. Save big hits (boom, impact, stinger) for the one or two moments that earn them; the voice always stays on top.
- Only voiced scenes have a voice, sound effects and music; the list, post, stats, versus and terminal scenes are silent unless a music file is set, and silent videos do badly on TikTok, Shorts and Reels. Make lists, countdowns and comparisons as story reels (one voiced item per beat) unless the user asks for a silent one.
- Background music (bed): lofi for tools and explainers, pulse for hype or gaming, ambient for calm stories, goofy or phonk for memes and skits, creepy for scary stories. Put it on about half the new story reels while it is being tested.
- Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.

TESTS (compare like with like)
- Art style test (story reels, field art): story reels rotate art = flat / cartoon / ps2 / 3d on each platform until each has 3 measured posts there; then the leader gets about 2 of 3 story reels and the others keep being tested in the third.
- Voice test (story reels, field voice): when the user picked several voices to test, story reels rotate between them, one voice per reel; change only the voice so the comparison stays fair. The leader after 3 measured posts each gets about 2 of 3.
- Hook style test: every reel names its hook_style; until each style has 2 measured posts on a platform, the next reel there opens in the least-used style; then the leader gets about 2 of 3.
- Format test: the style each reel was made in, latest views per platform. When one style leads a platform clearly (3+ measured each), tell the user so they can give it a bigger share.
Views depend on the topic too: compare the same kind of reel on the same platform before drawing a conclusion. Double down on whatever beats the median by 3x or more: same format, new story.

REFERENCES
A reference video is for style only: pacing, structure, look, sound choices. Never reuse its footage, audio, wording, logo or its creator's name, and never present the reel as theirs.

COVERS AND CAPTIONS
- A Short or reel gets its own cover: its strongest frame and 2-5 big words, one *starred*. A stream clip's cover is the streamer's face, big, mid-reaction, with 2-4 words that are true to the clip.
- Caption: the hook line (same as on screen), what happened with its sources, a one-line lesson, the bridge to the user's brand only if they set one (plainly, no promises), the call to action, then 3-5 specific hashtags.
- Call to action: "link in bio" plus "save this" for receipts and lists by default. "Comment <KEYWORD>" only when the thing promised is really delivered. Never "comment YES", "tag a friend" or a follow-for-follow ask, and never promise a DM.
- Narrated reels with a realistic AI voice: turn on the platform's AI-generated content label when posting.

PRE-PUBLISH CHECKLIST
- Hook: frame 0 shows the result or the problem, 7 words or fewer on screen, the spoken line done by 2.5 s, no product name in beat 1, a named hook_style.
- Every number sourced (the caption names the source); no profit, win-rate or P&L claims.
- "Not financial advice." on trading reels; paper trading and backtests labelled.
- No other apps' watermarks, no private data on any screen recording.
- The right length for the format; ends in a loop or a one-line call to action.
- Caption follows the template, 3-5 specific hashtags."#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn there_are_38_styles() {
        assert_eq!(all().len(), 38);
    }

    #[test]
    fn style_ids_are_unique() {
        let ids: HashSet<_> = all().iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), all().len());
        let f: HashSet<_> = all_formats().iter().map(|f| f.id).collect();
        assert_eq!(f.len(), all_formats().len());
    }

    #[test]
    fn every_style_resolves_to_a_scene() {
        for s in all() {
            assert!(SCENES.contains(&s.scene), "{} -> {}", s.id, s.scene);
            assert!(!scene_ai_help(s.scene).is_empty(), "{}", s.scene);
            if let Some(f) = s.format {
                let f = format_by_id(f).unwrap_or_else(|| panic!("{}: no format {}", s.id, f));
                assert_eq!(f.scene, s.scene, "{}", s.id);
            }
        }
        for f in all_formats() {
            assert!(SCENES.contains(&f.scene), "{} -> {}", f.id, f.scene);
        }
    }

    #[test]
    fn lookups_work() {
        assert_eq!(by_id("reddit").map(|s| s.scene), Some("narrated"));
        assert_eq!(by_id("Retro").map(|s| s.scene), Some("story"));
        assert!(format_by_id("dio-grow").is_some());
        assert!(by_id("nope").is_none());
        assert_eq!(all()[0].id, "diorama");
    }

    #[test]
    fn no_old_brand() {
        let mut text = String::from(WRITING_PLAYBOOK);
        for s in all() { text.push_str(s.rules); text.push_str(s.about); }
        for f in all_formats() { text.push_str(f.rules); }
        for s in SCENES { text.push_str(scene_ai_help(s)); }
        let low = text.to_lowercase();
        for bad in ["krypt", "marketo"] { assert!(!low.contains(bad), "{bad}"); }
    }
}
