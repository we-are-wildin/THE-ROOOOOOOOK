# ♜ THE ROOOOOOOOK ♜

```
    _   _   _
   | |_| |_| |
   |         |
    \       /
     |     |
     |     |
    /_______\
   /_________\
```

> *"Click the rook."*
> — Everyone who has ever played this game, and also the game

<p align="left">
  <img src="https://img.shields.io/badge/claude-%23D97757.svg?style=for-the-badge&logo=claude&logoColor=white" alt="Claude" />
  <img src="https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Fuck%20it-Ship%20it-blue?style=for-the-badge" alt="Fuck it">
   <img src="https://img.shields.io/badge/LICENSE-THE%20UNLICENSE-red?style=for-the-badge" alt="LICENSE">
</p>


**THE ROOOOOOOOK** is a clicker game the way a staring contest is a sport: technically yes, and you will lose.

**Rooks stolen to date:** every single one. Nobody has ever won. There is no winning. There is only a number, and a man who is thirsty.

---

## Table of Contents

1. [The Pitch](#the-pitch)
2. [How To Play](#how-to-play)
3. [The Threat: Dehydrated Levy](#the-threat-dehydrated-levy)
4. [Rook Fragments](#rook-fragments)
5. [The Sound Design](#the-sound-design)
6. [Installation](#installation)
7. [FAQ](#faq)
8. [System Requirements](#system-requirements)
9. [Technical Specifications](#technical-specifications)
10. [Building From Source](#building-from-source)
11. [Quality Assurance](#quality-assurance)
12. [Known Issues](#known-issues)
13. [Roadmap](#roadmap)
14. [Credits & Legal](#credits--legal)

---

## The Pitch

There is a number.
It is white.
There is a rook.
You click the rook.
The number goes up.

That is the game. That is **literally** the entire game, plus sound. We could have added a skill tree. We could have added crafting. We could have added a battle pass for a rook. We looked deep into our hearts and chose violence against feature creep instead.

Reviewers (imaginary) describe THE ROOOOOOOOK as:

- "A game."
- "Rook."
- "Why did it close?"
- "I clicked a rook 61 times and then a man took it. I need to lie down."

---

## How To Play

There are exactly three rules, and you will break the third one.

| # | Rule | Difficulty |
|---|------|-----------|
| 1 | Click the rook. | Trivial |
| 2 | Watch the number go up. | Trivial |
| 3 | Do **not** click too fast. | You have never been able to resist |

That's it. **Turn your volume on.** Levy is quiet at first. He does not stay quiet. There is no tutorial. There is a tiny grey "click the rook" that fades away after your first click, like the last shred of your dignity.

### Controls

| Input | Action |
|-------|--------|
| Left mouse button, on the rook | Rook goes up |
| Left mouse button, anywhere else | Nothing. The void does not care. |
| Keyboard | Decorative |

---

## The Threat: Dehydrated Levy

Deep in the corners of your screen lurks **Dehydrated Levy**.

Nobody knows how long he has been out there. Nobody has offered him a glass of water. All he wants is the rook, and honestly, relatable.

### Behavior

Levy is a creature of simple needs and very slow movement. He pays attention to how fast you click:

| Your clicking speed | What Levy does |
|---------------------|----------------|
| Chill (under 7 clicks per second) | Nothing. He backs away at a sad, dehydrated shuffle, and the sound fades away with him. Slowly. He has no energy. |
| **Spicy** (7+ clicks per second) | He picks a random edge of the window and starts creeping toward the rook, and **you start to hear him**. The faster you click, the faster he walks. |
| **Unhinged** (10+ clicks per second) | He walks noticeably faster. As he closes in, the room turns red and the rook starts to tremble. You can feel it. |
| *Levy touches the rook* | See below. |

**Important:** Levy comes from a random direction every time. Up, down, sideways, wherever he feels like. He's got a plan. It's a bad plan, but it's *his* plan.

### Levy has taken the rook. Now what?

1. The creeping sound cuts out. Silence. Then **the Rook Sound** plays, at full volume, all the way through.
2. Levy walks off with the rook, like it's a perfectly normal thing to do. In the same instant, and entirely behind your back, **you are paid in Rook Fragments** (more on those below).
3. The rook is carried away at a slight tilt. It does not consent.
4. The game waits for the sound to finish, because we respect the art, and then closes itself. **No "Game Over" screen. No retry button. No dignity.**
5. A pop-up appears. It says:

   ```
   ┌─────────────────────┐
   │ Rook                │
   ├─────────────────────┤
   │ ⓘ  Rook             │
   │                     │
   │         [ OK ]      │
   └─────────────────────┘
   ```

6. You click OK. There is nothing else you can do.

If you stop clicking fast in time, Levy gives up and wanders back off-screen at 5% of the journey per second, so it takes him about **20 seconds** to slouch all the way home. Take a breath. Click like a normal person. Or don't. We're not your mom, we're a rook.

---

## Rook Fragments

<p align="center">
  <img src="assets/rook_fragments.png" alt="A rook, shattered into pieces, surrounded by gold sparkles" width="160">
</p>

When a rook is taken from you, *something* has to be left behind. That something is **Rook Fragments**: the small, sparkly, deeply sad remains of a rook that was loved.

### The one rule

> **You can only earn Rook Fragments by getting caught by Levy.**

Not by clicking a lot. Not by clicking a little. Not by closing the game at a "good" moment. If you quit while Levy is still shuffling toward you, you walk away with **nothing**, and the rook is fine, and you've learned nothing about loss. The only way to get paid is to let him take it.

### How much you get

**1 Rook Fragment for every 5 points** you'd racked up when he caught you. Round down. Levy does not do change.

| Points when caught | Fragments |
|--------------------|-----------|
| 4 | 0 (he feels bad for you) |
| 60 | 12 |
| 100 | 20 |
| 1,000 | 200 (please go outside) |

You're paid **the instant Levy touches the rook**, and it's saved to disk right then. If you slam Alt+F4 during the getaway, the fragments are still yours. Levy is a thief, not a cheat.

### Seeing them

Close the game. Open it again. A **gold number** slides down from the top right of the window, next to a tiny shattered rook, and ticks upward until it reaches your total. It hangs there for a moment so you can feel something, then slides back up and away. If you have 0 fragments, it doesn't show up at all, because a gold 0 is just rude.

### What can you spend them on?

Nothing.

*Yet.* Every great currency starts out useless. Salt, tulips, and the Beanie Baby all started out exactly this valuable.

### Where they live

Your fragments are stored in a tiny text file:

```
%APPDATA%\THE_ROOOOOOOOK\save.txt
```

It contains one line, like `fragments=12`. You can delete it to reset your fragments to zero, which is a fresh start and also a tragedy. You *can* edit it to give yourself a billion fragments, but the rook will know, and so will Levy. For testing, set the `ROOOK_SAVE_DIR` environment variable to put the file somewhere else.

---

## The Sound Design

Two sounds. That's the whole soundtrack. We're minimalists, or we ran out of budget, which is the same thing but more fun to say.

| Sound | When it plays | What it does |
|-------|---------------|--------------|
| **The Approach Sound** | While Levy is on his way | Loops. Starts as a barely-there whisper the moment he sets off, and gets **louder the closer he gets**. By the time he's next to the rook it is at full volume and you are sweating. |
| **The Rook Sound** | The instant the rook is stolen | Plays once, at full volume, start to finish. The game will not close until it's done. |

The volume is tied directly to how close Levy is, not to how fast you click. So if you panic, slow down, and he turns back, the sound fades back down with him. Your ears will tell you how much trouble you're in before your eyes do. This is called "audio-driven dread," and we invented it just now.

**Pro tip:** play with headphones. **Anti-pro tip:** play with headphones at night. **Actual advice:** please don't.

---

## Installation

1. Turn your volume up (not all the way, you'll thank us).
2. Double-click `THE_ROOOOOOOOK.exe`.
3. That's the whole installation.

There is no installer. There is no launcher. There is no account. There is no "Please sign in to continue clicking." It doesn't need the internet, because the rook is already here, and so is Levy.

### "Windows protected your PC"

Windows will probably show you a blue box saying it doesn't recognize this app. That is fair, because it is a game about a rook and a man made of dust, and Windows has seen things, but not *these* things.

Click **More info → Run anyway**. The `.exe` isn't signed because a code-signing certificate costs real money, and that money is currently being spent on glasses of water for Levy.

If your antivirus gets suspicious too, I understand. A small program that opens a window and then *deliberately closes itself and shouts "Rook" at you* does look a little shady.

---

## FAQ

**Q: Is there a way to win?**\
A: No.

**Q: Is there a way to lose?**\
A: Yes, and you'll find it in about eight seconds.

**Q: What is the highest score?**\
A: There is no leaderboard. There is no save file. The number lives and dies with the window. Every run is a fresh rook, and every rook ends the same way. Chess players call this "the endgame." We call it Tuesday.

**Q: Can I save my progress?**\
A: No. The rook is not yours to keep. You are merely babysitting it.

**Q: Why did the game close by itself?**\
A: Because Levy took the rook. That's the design. That's the whole bit.

**Q: Why did a pop-up appear that only says "Rook"?**\
A: Because there is nothing more to say. We workshopped other messages ("Oh no!", "Levy wins!", "Please drink water") and none of them hit as hard as just saying the thing.

**Q: Why is Levy "dehydrated"?**\
A: We don't want to talk about it. Please drink some water. Like, right now. We'll wait.

**Q: Can I earn Rook Fragments without getting caught?**\
A: No. You can *only* earn them by letting Levy take the rook. This is the central tragedy of the economy.

**Q: I closed the game at 300 points. Where are my fragments?**\
A: Nowhere. You left. The rook is unharmed and you have nothing. Come back when you're ready to suffer.

**Q: Why didn't the gold number show up?**\
A: You have 0 fragments. Get caught first. We said that already, a lot.

**Q: Can I mute it?**\
A: You can turn your PC's volume down. You cannot turn Levy down. These are different things.

**Q: Why does the game take a few seconds to close after the rook is stolen?**\
A: Because the Rook Sound is still playing, and we're not going to cut it off mid-sound. That would be disrespectful to the rook, the sound, and the man.

**Q: Why did the creeping sound start before I even saw Levy?**\
A: He's walking in from off-screen. You hear things before you see them. That's called being prey.

**Q: Can I fight Levy?**\
A: You can fight him by clicking slower. This is the hardest boss fight in gaming, because the weapon is *patience*.

**Q: Can I just click as fast as possible anyway?**\
A: Yes! And Levy will take the rook in somewhere between five and ten seconds. People call this "speedrunning." There is no category for it. We checked.

**Q: What if I click really slowly and never lose?**\
A: Then you are a monk, and the number just goes up forever, and Levy sits in the dark, parched, watching. You are both winning and losing. Chess is a lie.

**Q: Why does the title have so many Os?**\
A: Because the rook is *tall*. It takes a lot of Os to get that high. Count them. There are eight. This was not an accident. Well. It was an accident the first time, and then we committed.

**Q: Can I play with a controller?**\
A: What would the controller click? The rook? Think about what you're asking.

**Q: Is the rook okay?**\
A: No.

**Q: Does the rook ever come back?**\
A: You can reopen the game and get a brand new rook, a brand new 0, and a brand new Levy, still thirsty. The old rook is gone. We don't talk about the old rook.

**Q: Is Dehydrated Levy based on a real person?**\
A: Dehydrated Levy is a creature. A mythical one. If he resembles anyone, that's a coincidence, and if he's thirsty, that's between him and his water bottle.

---

## System Requirements

| | Minimum | Recommended |
|---|---------|-------------|
| **OS** | Windows, probably a recent one | Windows, but happy |
| **CPU** | Any CPU that can draw one rook | Any CPU that can draw one rook, *smugly* |
| **RAM** | Enough for one rook | Enough for one rook and one Levy |
| **GPU** | Something with OpenGL | Something with OpenGL that believes in itself |
| **Sound** | Anything that makes noise | Anything that makes noise *and* regret |
| **Storage** | About 2.2 MB (that's the rook, Levy, one font, two sounds, and some regret), plus a save file the size of a sneeze | About 2.2 MB |
| **Internet** | Never | Absolutely not |
| **Mouse** | Required | A good one, you're going to need to restrain it |
| **Patience** | Required | Required |
| **Water** | N/A | For Levy |

---

## Technical Specifications

For people who like technical specifications, which is to say, nobody, but here they are:

- **Language:** Rust 🦀 (the crab approves of rooks. Crabs move sideways, rooks move in straight lines; they're basically in a feud)
- **Graphics:** [macroquad](https://github.com/not-fl3/macroquad)
- **Window:** 800 × 640, not resizable (the rook has a very specific personal-space requirement)
- **Dependencies at runtime:** Standard Windows DLLs only (including the Windows audio ones), no weird extra files. It's one `.exe`. One. Treat it kindly.
- **Number color:** White. This was non-negotiable.
- **Number font:** DejaVu Sans Bold, which is a lovely font that came to this project with no idea what it was in for
- **Sprites:** One rook. One Levy. Fully organic, gluten free.
- **Audio:** macroquad's built-in audio engine. Plays WAV and OGG, not MP3, so the two original MP3s were converted to 44.1 kHz stereo OGG Vorbis and baked directly into the `.exe` (no loose sound files to lose)
- **Approach Sound volume:** 4% when Levy first appears, rising smoothly to 100% when he reaches the rook
- **Approach Sound behavior:** loops while Levy is around, stops when he's gone
- **Rook Sound length:** about 3.5 seconds, and the game stays open for 3.8 seconds after the theft so it can finish
- **Rook Fragments payout:** points ÷ 5, rounded down, paid and saved the moment Levy grabs the rook
- **Save file:** `%APPDATA%\THE_ROOOOOOOOK\save.txt`, one line of plain text, written safely (to a temp file, then swapped in) so a crash mid-save can't eat your fragments
- **Fragments banner:** gold, top right, slides in over 0.6 s while counting up (longer counts for bigger totals, 0.8 s to 3 s), holds for 0.9 s, slides out over 0.6 s
- **Levy detection threshold:** 7 clicks within the last 1 second
- **Levy approach speed:** starts slow, gets faster the more you click. His whole journey takes anywhere from a few seconds (frenzy) to... well, he'll make it, eventually.
- **Levy retreat speed:** a leisurely 5% of the path per second
- **Win condition:** None
- **Lose condition:** Rook

### Behind the scenes: how the pop-up works

When Levy steals the rook, the game has to close **itself** *and* show a pop-up. But a program can't really do both: if the window is dead, there's nobody left to say "Rook."

So the game launches a **second copy of itself**, hands it a single secret instruction (`--rook`), and then dies. The second copy does one thing: it says "Rook," then it also dies.

Two programs. One purpose. Zero survivors. It's the most dramatic thing in this entire repository and it's about a rook.

### Cheat codes

There is exactly one:

```
THE_ROOOOOOOOK.exe --rook
```

This skips the game entirely and gives you the pop-up directly. It's like winning, except you also lose. Every time.

---

## Building From Source

You don't need Windows to build this. You can build it from Linux, which is how the original `.exe` was made. The `.exe` came out of a Linux box, and the box did not know what a rook was. It just did the job.

### What you need

- Rust (stable, recent)
- The Windows GNU target: `rustup target add x86_64-pc-windows-gnu`
- The MinGW-w64 cross-compiler (on Ubuntu/Debian: `sudo apt install gcc-mingw-w64-x86-64-win32 binutils-mingw-w64-x86-64`)

> Building the Windows `.exe` needs no audio libraries. If you want to run the tests or build natively **on Linux**, you'll also need ALSA headers (`sudo apt install libasound2-dev`).

> The `win32` flavor of MinGW matters: it keeps the `.exe` free of extra mingw DLLs. The `posix` flavor will cheerfully demand a DLL you don't have, and then your friend gets an error about a missing file that is, again, not a rook.

### Build it

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Your shiny new `.exe` will be at:

```
target/x86_64-pc-windows-gnu/release/the_rooooooooook.exe
```

Rename it to `THE_ROOOOOOOOK.exe` for maximum drama.

### Building on Windows

```bash
cargo build --release
```

This also works. It's the same game. It's the same rook. Levy is equally thirsty.

### Running the tests

```bash
cargo test
```

There are **seven** tests. The first four check that Levy:

1. Never shows up if you click like a calm, well-adjusted adult
2. Eventually takes the rook if you mash the mouse like a gremlin, but *not instantly* (he's slow, he's thirsty, give him a moment)
3. Gives up and goes home if you calm down
4. Gets *louder*, never quieter, as he gets closer (the Approach Sound only ever goes up)

The other three are about money:

5. Pay out exactly 1 Rook Fragment per 5 points, rounding down
6. The save file round-trips, and shrugs off garbage (`fragments=banana` is treated as zero, as it should be)
7. The gold banner slides in, only ever counts *up*, lands on exactly your total, holds, leaves, and then is gone

Yes, we wrote unit tests for a man's emotional journey. That's how seriously this project takes itself, which is not at all, but with great rigor.

---

## Quality Assurance

The QA department consisted of:

- 🧪 One Linux machine
- 🤖 One robot that clicked at about 12 clicks per second without feeling anything
- 🖥️ One virtual monitor that nobody was watching
- ⚖️ Four unit tests
- 🔊 One virtual sound card, with a recording device taped to it (figuratively)
- 💾 One scratch save folder that was deleted and re-created more times than anyone should admit

Using this setup, we confirmed that:

- ✅ The rook shows up
- ✅ The number goes up when you click the rook
- ✅ Levy creeps in from the side when the robot clicks too fast
- ✅ Levy takes the rook, the game closes, and the "Rook" message happens
- ✅ Levy's black photo background does not show as an ugly black square (it did at first, and it was a crime)
- ✅ Silence at the start, then the Approach Sound fades in when Levy sets off and gets louder as he nears
- ✅ The Rook Sound plays in full at the moment of the theft, *then* the game closes
- ✅ Quitting early earns **no** save file and **no** fragments
- ✅ Getting caught writes the correct fragment count to the save file
- ✅ Reopening the game slides the gold number in from the top right, counts up to the right total, holds, and slides away, and just *opening* the game never changes your total
- ✅ A brand-new player with 0 fragments does not see a banner

What a real human has confirmed: the game (rook, Levy, **and the audio**) works on a real Windows PC, which they announced to the world as "LMAO IT WORKS." That's the gold standard of QA.

What we have **not** done: run the *Rook Fragments* update on a real Windows machine yet. That part was tested on the Linux build against a fake monitor, a fake sound card, and a robot with no feelings. If it misbehaves on Windows, that's a bug, and the bug is welcome to fight Levy.

---

## Known Issues

- **Levy is not actually dehydrated.** He's a still image. He cannot become more or less hydrated. This is a metaphor. (A *wet* one.)
- **There is no way to win.** Working as intended.
- **The rook cannot fight back.** Rooks are known for their strong, straight lines and zero self-defense. A tragic oversight in the 1,500-year-old design of chess.
- **After 18,446,744,073,709,551,615 clicks the number wraps back around to 0.** Please do not tell Levy. He'd wait it out.
- **Sometimes Levy gets super close to the rook but then you slow down and he goes away.** This is not a bug. This is *suspense*.
- **The Approach Sound restarts from the beginning every time Levy comes back.** That's not a bug, that's the sound of dread being recycled.
- **You can't earn Rook Fragments if you never get caught.** Working as intended. Patience is poverty.
- **Rook Fragments currently buy nothing.** Also working as intended. See: every currency in its first week.
- **Levy sometimes shuffles right behind the number.** This is a feature. He knows what he's doing.
- **Clicking the rook 61 times makes you feel powerful.** This is a known side effect. It will pass.

---

## Roadmap

Planned features, in order of priority:

- [x] A rook
- [x] A number
- [x] A man who wants the rook
- [x] Sound, so you can hear him coming
- [x] Rook Fragments, so losing feels like progress
- [ ] Something to spend Rook Fragments on *(we'll see)*
- [ ] Water for Levy *(never)*
- [ ] **THE ROOOOOOOOK 2: Queen's Gambit: Levy's Revenge** *(never)*
- [ ] Multiplayer: one person is the rook, the other is Levy *(never)*
- [ ] A third sound *(we don't have the budget for a third sound)*
- [ ] Achievements ("You clicked", "You clicked again", "Rook") *(never)*
- [ ] DLC: A bishop *(absolutely not)*
- [ ] Mobile version *(have you ever tried to click a rook on a phone while a man approaches? There's no room)*

---

## Credits & Legal

- **Rook:** Provided by the author, who stands by their rook
- **Levy:** Provided by the author, who is responsible for Levy
- **Rook Fragments icon:** One rook, drawn from the original, cracked from an impact point and thrown apart, with gold sparkles added for tragic glamor
- **Sounds:** Provided by the author (the Approach Sound and the Rook Sound), converted from MP3 to OGG so the game could play them
- **Font:** [DejaVu Sans Bold](https://dejavu-fonts.github.io/), used under its own very generous free license
- **Engine:** [macroquad](https://github.com/not-fl3/macroquad), a small, fast Rust game library that had no idea it would end up here
- **Compiled by:** An AI in a sandbox, directed by a human with a very clear vision (the vision was: Rook)
- **Pop-up text:** Rook

**Disclaimer:** The authors are not responsible for stolen rooks, thirsty creatures, existential dread, or sudden urges to hydrate. No rooks were harmed in the making of this game. Several were stolen. Those are different things, legally.

**License:** Do whatever you want with it. But if you make a sequel, give Levy some water.

---

<p align="center">
  <b>Rook.</b>
</p>
