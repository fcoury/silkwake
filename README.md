# Silkwake

By **Felipe Coury** · [@fcoury on X](https://x.com/fcoury)

Swim through five seas and trap the Mother of Pearls. Your wake is a ribbon
of silk. A dotted line joins your head to the oldest part of the ribbon.
Every creature inside turns gold.

![Silkwake title screen with three glowing jellyfish beside the dive menu](assets/title-screen.png)

## Play

Run `cargo run --release --locked` in this directory with Rust 1.89 or newer.
Use a truecolor terminal at least 76 columns wide and 23 rows tall. Try
120 × 36 for a clearer view. This is a standalone game with its own Cargo
workspace. No editor, plugins, or external assets are required.

| Key | Action |
| --- | --- |
| Enter | Start a random dive. Skip the lesson if you already know it. |
| D on the title screen | Play today's dive. It changes at midnight UTC. |
| T on the title screen | Practice your first loop. |
| Arrows, WASD, or HJKL | Tap to change direction. You keep swimming. |
| Space | Seal the shaded area, catch gold creatures, and clear shots inside. |
| X | Dash through danger. A bright ring means you are shielded. |
| P or Esc | Pause and see controls and upgrades. |
| M | Toggle synthesized sound on macOS. Sound starts off. |
| 1–3 | Choose an upgrade after clearing a sea. |
| R from pause or results | Replay the same dive from the first sea. |
| Q | Quit from the title or results. From pause, abandon the dive. |

## Catch more

- Turn wide. Only your head takes damage. Your silk can cross itself.
- Don't wait too long. The tail starts to follow you once you use up your silk.
- A catch of three scores 900 before multipliers. Three single catches start at
  100 each. Catch again within five seconds to raise your multiplier up to ×5.
  Taking damage or sealing an empty loop breaks the chain.
- Orange dots warn of an attack. Red needles lunge along that line.
  Violet bells fire shots. Taking damage restores your dash.
- In the fifth sea, catch the large eye five times. Only loops containing the
  eye earn points here. Each hit adds 800 base points before multipliers.
  Victory earns 5,000 extra points per remaining life.

Replaying a dive preserves each sea's opening layout. The same upgrade picks
lead to the same offers. Reinforcements respond to your play.

## Local records

Completed dives save your best score, largest catch, victory count and daily
best. On macOS, records live in `~/Library/Application Support/silkwake`.
On Linux, they live under `$XDG_STATE_HOME/silkwake` or
`~/.local/state/silkwake`. On Windows, they live under
`%LOCALAPPDATA%\silkwake`. Set `SILKWAKE_HOME` to use a different directory.
