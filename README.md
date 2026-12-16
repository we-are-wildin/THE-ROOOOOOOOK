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
5. [The Shop](#the-shop)
6. [Normal Levy](#normal-levy)
7. [The Sound Design](#the-sound-design)
8. [Installation](#installation)
9. [No Escape](#no-escape)
10. [One Rook At A Time](#one-rook-at-a-time)
11. [FAQ](#faq)
12. [System Requirements](#system-requirements)
13. [Technical Specifications](#technical-specifications)
14. [Building From Source](#building-from-source)
15. [Quality Assurance](#quality-assurance)
16. [Known Issues](#known-issues)
17. [Roadmap](#roadmap)
18. [Credits & Legal](#credits--legal)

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

That's it. **Turn your volume on.** Levy is quiet at first. He does not stay quiet. There is no tutorial. There is a tiny grey "click the rook" that fades away after your first click, like the last shred of your dignity. Underneath it, in even smaller letters, is a tiny hint about the **P** key. Pay attention to the P key, because it disappears the moment you click the rook, and so does the P key.

### Controls

| Input | Action |
|-------|--------|
| Left mouse button, on the rook | Rook goes up |
| Left mouse button, anywhere else | Nothing. The void does not care. |
| **P** | Opens the menu **before your run starts** (before your first click on the rook), closes it again. After that, it does nothing. Details in [The Shop](#the-shop). |
| Any other key | Decorative |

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
4. The game waits for the sound to finish, because we respect the art, and then closes itself. **You cannot close it early.** The X button, Alt+F4, and the taskbar's "Close window" are all ignored until Levy is done. **No "Game Over" screen. No retry button. No escape. No dignity.**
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

You're paid **the instant Levy touches the rook**, and it's saved to disk right then. You can't slam Alt+F4 during the getaway to get away (see [No Escape](#no-escape)), but even if you killed the game from Task Manager, the fragments are still yours. Levy is a thief, not a cheat.

### Seeing them

Close the game. Open it again. A **gold number** slides down from the top right of the window, next to a tiny shattered rook, and ticks upward until it reaches your total. It hangs there for a moment so you can feel something, then slides back up and away. If you have 0 fragments, it doesn't show up at all, because a gold 0 is just rude.

### What can you spend them on?

[The Shop](#the-shop). Press **P**.

### Where they live

Your fragments are stored in a tiny text file:

```
%APPDATA%\THE_ROOOOOOOOK\save.txt
```

It contains one line, like `fragments=12`. You can delete it to reset your fragments to zero, which is a fresh start and also a tragedy. You *can* edit it to give yourself a billion fragments, but the rook will know, and so will Levy. For testing, set the `ROOOK_SAVE_DIR` environment variable to put the file somewhere else.

---

## The Shop

You've been taking losses for a while now. Time to *invest in* your losses.

### Opening it

1. **Press P** to open the menu (before your first click on the rook, see below). A **SHOP** button slides up in the bottom left.
2. **Click SHOP.** The *whole window* slides open to the left, like an overstuffed suitcase, and a sidebar full of overpriced items is revealed. At the same time, your gold Rook Fragments total slides down from the top right so you can watch it shrink.
3. **Press P again** and every menu closes, the window snaps back, and the gold number slides away.

While you're in P mode, **the game is frozen**. You can't click the rook, Levy doesn't move, and the Approach Sound goes quiet. The game dims a little so you remember it's on pause and not actually broken.

### The "shop before the run" rule

**The shop is only open before your run starts.** Your run begins the instant you click the rook for the first time. From that moment until Levy takes the rook, pressing P does nothing. Not when Levy is far away, not after you've calmed down, not after you've stopped clicking for a full minute to "just check something." The little *press P to open menu* hint vanishes at your first click as a polite warning.

This is on purpose. A shop you can open mid-run is a pause button you can use to hide from Levy, and pausing the game in the middle of a chase is called *cheating*. He has seen it before.

So the shop is for **preparing**. Buy your shields, buy your water, close the menu, and *then* click the rook, knowing you can't change your mind. Whatever you walk in with is whatever you've got.

### What's for sale

| Item | Price | What it does |
|------|-------|--------------|
| <img src="assets/icon_shield.png" width="32" align="center"> **Levy Protection** | **75** RF | Blocks Levy for **one strike**, then it breaks. You can hold up to **3** per run. |
| <img src="assets/icon_water.png" width="32" align="center"> **Glass of Water** | **60** RF | Hydrates Levy. Stackable **up to the 90% cap** (11 glasses). Every glass makes it more likely that Levy shows up as [**Normal Levy**](#normal-levy), but the water **wears off** with every visit. |

#### Levy Protection

When a *Dehydrated* Levy reaches the rook and you have a shield, the shield **bursts** in a ring of blue light, **BLOCKED!** floats up, and Levy gets knocked back about a quarter of the way along his path. You also get a free breather: your click spree is wiped, so he doesn't just walk right back in. One strike, one shield. If you have three, you get three. If you have none, you get **Rook**.

#### Glass of Water

Each glass takes **20% of the remaining chance** that Levy stays dehydrated. So:

| Glasses | Chance a new Levy is a Normal Levy (fresh water) |
|---------|--------------------------------------------------|
| 0 | 0% |
| 1 | 20% |
| 2 | 36% |
| 3 | 49% |
| 5 | 67% |
| 10 | 89% |
| **11** | **90% (the cap)** |

**The 90% cap.** The chance from water never goes above **90%**, and once your glasses reach it, **the shop refuses to sell you more.** The Glass of Water card shows how many you own out of the most you can hold (`owned 11/11`), and the button turns into a grey **MAX**. Some Levys are just thirsty no matter how much you spend, and the shop would rather not take your money for nothing. (A refused glass costs **nothing**.)

**The water runs down.** Your glasses start every run at **100%** fresh. Every time a **Normal Levy strikes the rook**, the water goes stale by a random **5 to 10 percentage points**. That freshness multiplies your chance of getting a Normal Levy, so as your water wears off, he shows up less and less:

| Water freshness | 11 glasses' chance (90% when fresh) |
|-----------------|-------------------------------------|
| 100% | 90% |
| 90% | 81% |
| 75% | 67.5% |
| 50% | 45% |
| 25% | 22.5% |
| 0% | 0%: bone dry, Levy is thirsty again |

It takes at least **10** Normal Levy visits to drain a fresh stack (if every roll is 10) and at most **20** (if every roll is 5). On average it's around 13. You'll see the freshness in the top left of the window as a small **blue percentage** under your glasses count (`x11` over `100%`), and every visit pops a little blue **-7%** (or whatever he took) to let you know.

### How it works with your wallet

- Purchases come out of your Rook Fragments **immediately, and permanently**. They're saved the moment you buy. No refunds, no "quit to get my money back."
- **Items only last for the current run.** A run ends when Levy takes the rook. If you quit with unused shields in your pocket, they vanish. They don't come back next time. Neither does the rook.
- What you're carrying shows in the top left of the window (a tiny shield and glass with an `x3` and an `x1` next to them) so you always know what you have. Your glasses also show a blue **freshness percentage** underneath, which starts at 100% and runs down as Normal Levys visit.
- The buy button turns **red** if you can't afford something, and says **MAX** when you're at 3 shields.

---

## Normal Levy

<p align="center">
  <img src="assets/normal_levy.png" alt="Normal Levy: a bearded man with round glasses, a big smile, and a purple-teal hoodie" width="160">
</p>

If you've bought some water, a different Levy might show up. He's well-hydrated. He's well-adjusted. He smiles. He is **Normal Levy**, and he's the best thing that will ever happen to your rook.

You can tell him apart immediately, because **the room does not turn red**, the rook does not tremble, and he's not looking at you like a man who hasn't had water since the previous patch.

### What he does

When Normal Levy reaches the rook, he doesn't steal it. He:

1. **Multiplies your current points by 1.1.** (A golden **x1.1** floats up from the number. Rounded *up*, so he's always worth at least +1 point. He's generous.)
2. **Moves the rook one square.** A chessboard fades in behind the rook and slides by exactly one square, like the rook got shoved to the next tile. It moves like a real rook: straight up, down, left, or right, *away* from where Levy came from.
3. **Strolls off.** The board fades out. He leaves. You keep clicking. Nobody is stolen from, which feels deeply strange.

Since fragments are paid out based on your points when you're eventually caught, Normal Levy is basically a **10% payout boost**, per visit, handed to you by a very friendly man. Every glass of water is an investment in that man, an investment that loses 5 to 10% of its value every time he shows up. Enjoy him while he lasts.

### Spotting the difference

| | Dehydrated Levy | Normal Levy |
|---|---|---|
| Mood | Thirsty | Hydrated |
| Screen turns red as he approaches | Yes | No |
| Rook trembles | Yes | No |
| Reaches the rook | Steals it, game over | Points x1.1, pushes it a square |
| Blocked by Levy Protection | Yes | Not needed |
| Sound | The Approach Sound | The same Approach Sound (you don't get to know in advance) |

Yes, he uses the same scary sound. A Normal Levy sneaking up on you with the dread music is the funniest kind of surprise. That was the intention.

---

## The Sound Design

Three sounds. That's the whole soundtrack. We're minimalists, or we ran out of budget, which is the same thing but more fun to say.

| Sound | When it plays | What it does |
|-------|---------------|--------------|
| **The Approach Sound** | While Levy is on his way | Loops. Starts as a barely-there whisper the moment he sets off, and gets **louder the closer he gets**. By the time he's next to the rook it is at full volume and you are sweating. |
| **The Rook Sound** | The instant the rook is stolen | Plays once, at full volume, start to finish. The game will not close until it's done. |
| **The Buy Sound** | Whenever you successfully buy something in the shop | A short, satisfying blip. Plays once per purchase. If you can't afford it, you get silence and a red button, which is worse. |

The volume is tied directly to how close Levy is, not to how fast you click. So if you panic, slow down, and he turns back, the sound fades back down with him. Your ears will tell you how much trouble you're in before your eyes do. This is called "audio-driven dread," and we invented it just now.

While you're in the shop (P mode), the Approach Sound is paused. Even Levy respects the shop.

**Pro tip:** play with headphones. **Anti-pro tip:** play with headphones at night. **Actual advice:** please don't.

---

## Installation

1. Turn your volume up (not all the way, you'll thank us).
2. Double-click `THE_ROOOOOOOOK.exe`.
3. That's the whole installation.

There is no installer. There is no launcher. There is only **one** of it: see [One Rook At A Time](#one-rook-at-a-time) below. There is no account. There is no "Please sign in to continue clicking." It doesn't need the internet, because the rook is already here, and so is Levy.

### "Windows protected your PC"

Windows will probably show you a blue box saying it doesn't recognize this app. That is fair, because it is a game about a rook and a man made of dust, and Windows has seen things, but not *these* things.

Click **More info → Run anyway**. The `.exe` isn't signed because a code-signing certificate costs real money, and that money is currently being spent on glasses of water for Levy.

If your antivirus gets suspicious too, I understand. A small program that opens a window and then *deliberately closes itself and shouts "Rook" at you* does look a little shady.

---

## No Escape

Once Levy touches the rook, **you cannot close the game.**

For the roughly 4 seconds it takes him to carry the rook away and for the Rook Sound to finish, every way of closing the window is ignored:

- The **X** button: nothing.
- **Alt+F4**: nothing.
- Right-clicking the taskbar icon and choosing **Close window**: nothing.

You're not being held hostage; you're being held *witness*. Levy is carrying your rook off screen, and you are going to watch it happen, and hear the entire sound, and *then* the game will close itself, and *then* you get the pop-up.

Outside the getaway the window closes the normal way, instantly. Close the game while Levy is still shuffling toward you and it just closes. (You earn **nothing**, as usual: see [the one rule](#the-one-rule).) The only time it's off limits is the moment the rook is actually being taken.

Task Manager can still kill the game, because Windows isn't *that* easily bossed around, but that's just rude. Your Rook Fragments were saved the instant Levy touched the rook, so you'll still get paid. You'll just have missed the show.

---

## One Rook At A Time

You can't run two copies of THE ROOOOOOOOK at once. There is exactly one rook in this universe, and it is not going to be cloned so you can hedge your bets against Levy.

If you try to launch a second copy while one is already running:

1. The second copy **refuses to start.**
2. The window of the copy that *is* running gets dragged to the front of your screen (and un-minimized, if you'd hidden it), so you can see where your rook has been the whole time.
3. A little pop-up tells you: *"THE ROOOOOOOOK is already running. One rook is enough."*

Once the first copy closes (or Levy takes the rook, and the game closes itself), you can start a new one. Fair warning: after the rook is stolen, the game spends its last few seconds finishing the Rook Sound, and during that time it still counts as running. Levy takes a moment to leave the building.

This also means two copies can never fight over your save file. Your Rook Fragments are safe from your own enthusiasm.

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

**Q: Why can't I close the game when Levy takes the rook?**\
A: Because that's the whole point of Levy taking the rook. The X button, Alt+F4, and the taskbar close are all ignored until he's finished. The game closes itself a few seconds later, right after the Rook Sound ends.

**Q: Does the game just never close?**\
A: It closes normally the rest of the time. The no-escape rule only applies during the getaway, which lasts under four seconds. Then it closes itself.

**Q: I tried to close the game during the getaway. Did I lose my fragments?**\
A: No. You were paid the instant Levy touched the rook, and it was saved right then. You just didn't get to leave early.

**Q: Why won't a second copy of the game open?**\
A: One rook, one Levy, one game at a time. If a copy is already running, the second one refuses to start and pulls the first one to the front of your screen instead. Close the first one (or lose the rook) and you can start another.

**Q: I double-clicked the game and nothing happened, just a pop-up?**\
A: The pop-up says it's already running. Look for the window: it should have just jumped to the front. If it didn't, check your taskbar. The rook is in there somewhere.

**Q: Can I get around it by copying the .exe somewhere else?**\
A: No. The lock isn't about the file, it's about *the game*. A copy of a copy is still a copy, and Levy only has one of him.

**Q: Why won't the menu open when I press P?**\
A: Your run has already started. The menu only opens *before* your first click on the rook. Once you've clicked the rook, P does nothing until the run is over, so you can't pause your way out of a chase. The shop is for preparing, not for panicking.

**Q: Why did the window just slide open to the left?!**\
A: You clicked SHOP. The window is the shop. The shop is the window. Don't think about it too hard.

**Q: What happens to my shields if I quit?**\
A: They're gone. Items last for one run. Your Rook Fragments (what's left after shopping) are saved, though.

**Q: I bought something and then closed the game. Where's my money?**\
A: Spent. Purchases are saved the second you make them, so you can't buy things and then quit to get a refund. We've met you.

**Q: Which Levy is that?**\
A: If the room is turning red and your rook is shaking, it's Dehydrated Levy, and you should stop clicking. If he's smiling and nothing is scary, it's Normal Levy, and you're fine. If you have no idea, you haven't bought any water, so it's definitely Dehydrated Levy.

**Q: Does Levy Protection block Normal Levy?**\
A: There's nothing to block. Normal Levy is nice. He just wants to push your rook one square and increase your score.

**Q: Why can't I buy more Glasses of Water?**\
A: You've hit the cap. Your glasses already give Levy a 90% chance of showing up as Normal Levy, and the shop refuses to sell more past that. The card says `owned 11/11` and the button says MAX.

**Q: What's the blue percentage under my glasses?**\
A: How fresh your water still is. It starts at 100% each run. Every time a Normal Levy strikes the rook, it drops by a random 5 to 10 points, and your chance of getting a Normal Levy drops with it. At 0%, the water's all used up.

**Q: Can I top the water back up?**\
A: No. The shop only opens before your run starts, and every run starts with fresh water. Once you're in, it's stale-water-or-nothing.

**Q: Why can't I buy a 4th shield?**\
A: The cap is 3 per run. Levy only needs to win once.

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
| **Storage** | About 2.3 MB (that's the rook, two Levys, one font, three sounds, two shop icons, and some regret), plus a save file the size of a sneeze | About 2.3 MB |
| **Screen width** | At least ~1200 px of room for the window to slide open (it grows to 1180 px wide) | A big monitor and no fear of expansion |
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
- **No escape:** the game takes over the window's close request, so the X button, Alt+F4, and taskbar "Close window" all become a flag the game checks every frame. Outside the getaway the game honors it immediately. During the getaway (the 3.8 seconds after Levy touches the rook) it ignores it. A close request that arrives on the same frame as the theft loses
- **Single instance:** a named Windows mutex (`Local\THE_ROOOOOOOOK_single_instance`, one per login session). A second copy finds the mutex already taken, brings the first copy's window to the front, shows a pop-up, and exits. The lock is released automatically when the game exits, however it exits (even a crash), so it can't get stuck. The little `--rook` pop-up helper skips this check, otherwise it could never say "Rook"
- **Window:** 800 × 640 normally; when the shop is open it **really** grows to 1180 × 640, moving its left edge outward so the game stays exactly where it was on your screen. If your window is within 380 pixels of the left edge of your main screen, it stops at the edge and the game gets nudged right instead
- **Shop prices:** Levy Protection 75 RF (max 3 per run), Glass of Water 60 RF (max 11 per run, because that's where the chance reaches 90%)
- **Normal Levy odds:** `min(1 − 0.8ⁿ, 90%) × freshness` for `n` glasses of water, rolled once each time Levy appears. Freshness starts at 100% and drops by a random whole number between 5 and 10 every time a Normal Levy strikes the rook (it stops at 0%)
- **Water cap:** you can't buy a glass once `1 − 0.8ⁿ` has reached 90%, which happens at 11 glasses. The shop shows `owned n/11` and a MAX button
- **Normal Levy payout:** points × 1.1, rounded up (`ceil`), done in whole-number math so there's no floating-point nonsense
- **Levy Protection knock-back:** sends Levy back to 25% of his path and wipes your click spree
- **Menu lock:** P only opens the menu before the run starts. The run starts with your first click on the rook, and from then on P is ignored for good (closing a menu that's already open always works, but you can't click the rook while one is open, so that can't happen mid-run)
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

There are **eighteen** tests. The first four check that Levy:

1. Never shows up if you click like a calm, well-adjusted adult
2. Eventually takes the rook if you mash the mouse like a gremlin, but *not instantly* (he's slow, he's thirsty, give him a moment)
3. Gives up and goes home if you calm down
4. Gets *louder*, never quieter, as he gets closer (the Approach Sound only ever goes up)

The next three are about money:

5. Pay out exactly 1 Rook Fragment per 5 points, rounding down
6. The save file round-trips, and shrugs off garbage (`fragments=banana` is treated as zero, as it should be)
7. The gold banner slides in, only ever counts *up*, lands on exactly your total, holds, leaves, and then is gone

The last ten are about the shop, its water, and its inhabitants:

8. Prices and caps: a failed purchase costs *nothing*, the 4th shield is refused for free, and glasses of water stop selling at the cap (and a refused glass is free too)
9. Glasses of water raise the Normal Levy chance with every glass, up to exactly 90%, and never past it, however much water you somehow have
10. Stale water makes Normal Levy rarer: 50% fresh water means half the chance, 0% means none, and more than 100% fresh isn't a thing
11. Water runs down by 5 to 10 points per strike, never below 0%, and it takes 10 to 20 strikes to drain a fresh stack
12. Normal Levy multiplies points by 1.1, rounding up (`10 → 11`, `11 → 13`, `1 → 2`, and `u64::MAX` stays `u64::MAX`, because no one is that good)
13. The menu only opens before the run starts, and is locked for good after the first click
14. A shield knocks Levy back and clears the click spree
15. Normal Levy pushes the rook the way a rook would move (never diagonally, that's a bishop's job)
16. The chessboard slides exactly one square, never backwards, and Levy leaves after
17. The window slides open smoothly, stops at the edge of your main screen instead of falling off it, and doesn't get confused by a monitor to the left of your main one

And one more, because we were on a roll:

18. Only one copy of the game can get in at a time. The second *and* third copies are refused, and once the first copy is gone a new one is let in

Yes, we wrote unit tests for a man's emotional journey. That's how seriously this project takes itself, which is not at all, but with great rigor.

---

## Quality Assurance

The QA department consisted of:

- 🧪 One Linux machine
- 🤖 One robot that clicked at about 12 clicks per second without feeling anything
- 🖥️ One virtual monitor that nobody was watching
- ⚖️ Eighteen unit tests
- 🔊 One virtual sound card, with a recording device taped to it (figuratively)
- 💾 One scratch save folder that was deleted and re-created more times than anyone should admit
- 🧑 One **real human** with a **real Windows PC**, who is the only reason any of this counts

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
- ✅ Pressing **P** shows the SHOP button, and the game dims and freezes
- ✅ Clicking SHOP slides the window open **to the left** (800 → 1180 wide, left edge moved out 380 px, game area unmoved), and pressing P again snaps it back to its original size and place
- ✅ The currency slides down when the shop opens, shows the balance, and counts down as you buy
- ✅ Buying: the right amount comes out, the save file updates immediately, the 4th shield is refused, the item counts show in the top left, and a broke player gets a red button
- ✅ Pressing **P** before the first click opens the menu, and pressing it again closes it
- ✅ After the first click on the rook, **P does nothing**, even after 4 seconds of not clicking at all (this one used to be a bug: the old lock only covered the first second after a click), and the "press P" hint is gone
- ✅ Clicking where the SHOP button would be, mid-run, does nothing: the window stays 800 wide
- ✅ With lots of water, Normal Levy shows up (no red screen), strikes for x1.1, and the chessboard slides one square and fades
- ✅ Trying to buy 14 glasses of water buys exactly **11** (the cap) and then refuses: the balance dropped by exactly 11 × 60, the card says `owned 11/11` and the chance reads 90%, and the button says MAX
- ✅ The blue freshness percentage under the glasses count starts at 100% and drops by 5 to 10 with each Normal Levy strike (seen going 100% → 90% → 83% → 74% in one run), with a blue `-N%` popup each time
- ✅ With 3 shields, exactly 3 strikes get blocked (ring, "BLOCKED!", HUD count drops) and the 4th takes the rook and pays out fragments
- ✅ Closing the window normally (a real close request, the same message the X button sends) still shuts the game right away when Levy isn't taking the rook
- ✅ Close requests during the getaway are ignored: 11 in a row did nothing, and the game closed itself on schedule (about 3.9 seconds after the catch), with the "Rook" pop-up right after
- ✅ Launching the game a second (and third, and fourth) time while one is running is refused, and there is still exactly one game window afterwards
- ✅ The "Rook" pop-up helper still works while a game is running, and once the first copy is closed a new one can start

### The human review

A real human ran the game on a real Windows PC, and the verdicts so far are:

| Version | Verdict |
|---------|---------|
| Rook, Levy, and the audio | **"LMAO IT WORKS"** |
| Rook Fragments, the Shop, the window sliding open to the left, Normal Levy, and the Buy Sound | **"PEAK AT ITS FINEST"** |

That means the scariest part of this project, which was asking Windows to resize and move the game window about 20 times in a third of a second, **survived contact with a real PC**. The fake monitor and the robot said it would. Now an actual human with an actual monitor agrees. That's the gold standard of QA, and it is also the only standard we have.

What we have **not** done: have a human try the one-copy-at-a-time rule or the no-escape rule on a real Windows PC yet. The no-escape rule was tested on Linux with real window-close messages, and on Windows it uses the same mechanism (the game's own handling of the close request), but the real Windows run is still pending.

Also not done: have a human try the one-copy-at-a-time rule on a real Windows PC yet. It was tested for real on Linux (a second launch gets refused in a few milliseconds and the first window stays put), and the Windows version uses a standard Windows "mutex" that compiles and links cleanly, but the real Windows run is still pending. And we haven't tested on every Windows machine ever made. Yours might be different. If something misbehaves, that's a bug, and the bug is welcome to fight Levy.

---

## Known Issues

- **Levy is not actually dehydrated.** He's a still image. He cannot become more or less hydrated. This is a metaphor. (A *wet* one.)
- **There is no way to win.** Working as intended.
- **The rook cannot fight back.** Rooks are known for their strong, straight lines and zero self-defense. A tragic oversight in the 1,500-year-old design of chess.
- **After 18,446,744,073,709,551,615 clicks the number wraps back around to 0.** Please do not tell Levy. He'd wait it out.
- **Sometimes Levy gets super close to the rook but then you slow down and he goes away.** This is not a bug. This is *suspense*.
- **The Approach Sound restarts from the beginning every time Levy comes back.** That's not a bug, that's the sound of dread being recycled.
- **You can't earn Rook Fragments if you never get caught.** Working as intended. Patience is poverty.
- **You can't close the game during the getaway.** That's on purpose. It takes under four seconds. Breathe.
- **You can't run two copies, even if you really want to.** That's the point. Also, during the few seconds after Levy takes the rook, the dying game still counts as running, so a too-eager relaunch will be politely refused.
- **You can't stockpile unlimited water.** The shop stops at 11 glasses (the 90% cap). It's not a bug, it's an intervention.
- **Your water gets stale.** Every Normal Levy visit costs 5 to 10 points of freshness, and you can't go back to the shop to restock because your run has started. Hydration is a one-time investment.
- **Items don't carry over to the next run.** Shields and water last until the rook is taken or you quit. Rich people lose things too.
- **You can't open the shop once your run has started.** Not mid-chase, not when Levy is far away, not when you've been standing still for a minute. Shop *before* you click.
- **Normal Levy uses the same scary sound as the other Levy.** Not a bug. A trap.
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
- [x] Something to spend Rook Fragments on
- [ ] A *third* thing to spend Rook Fragments on *(we can only dream)*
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
- **Sounds:** The Approach Sound and the Rook Sound are provided by the author, converted from MP3 to OGG so the game could play them
- **Buy Sound:** Sound effect by **[alexzavesa](https://pixabay.com/vi/users/alexzavesa-24262182/)** on [Pixabay](https://pixabay.com/), converted from MP3 to OGG so the game could play it
- **Normal Levy:** Provided by the author, who has seen Levy hydrated and wanted the world to see it too
- **Shop icons (Levy Protection and Glass of Water):** One shield with a rook on it, one glass of water. Drawn for this project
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
