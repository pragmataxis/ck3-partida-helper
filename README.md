# CK3 Partida Helper

A desktop program that mines **Crusader Kings III** info and shows it in user-friendly tables, such as buildings or cultures.
It also features a **Holding → District → Buildings** planner utility for a game campaign.

It reads and processes only the game files it needs, seeding a local database with the data and displaying it (without AI help 🤨).
You provide these game files by configuring your game installation folder in the Settings page.

> **Game version:** CK3 **1.21.x**.

## Setup

Configure the *game-path* in **Settings**, and start the database *seeding* (it can take a couple minutes; database size is around 52MB with all DLCs). Then it'll be ready to use.

## Dev info

This is a personal learning project that started as an excuse to learn Rust, so the code is heavily commented in Spanglish.

| | Technology |
|-------|------------|
| App framework | Tauri v2 |
| Frontend | SvelteKit (Svelte 5) + TypeScript|
| Backend | Rust |
| Database | SQLite |

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.96+ (stable)
- [Node.js](https://nodejs.org/) 24+ and npm 11+
- [Tauri v2 prerequisites](https://tauri.app/start/prerequisites/) for your OS (on Windows: Microsoft C++ Build Tools and WebView2)
- A local installation of Crusader Kings III

### Getting Started

```bash
# Clone the repository
git clone https://github.com/pragmataxis/ck3-partida-helper.git
cd ck3-partida-helper

# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build a production bundle
npm run tauri build
```

## Project Structure

```
src                     SvelteKit frontend
├───lib
└───routes
src-tauri               Rust backend
├───migrations
└───src
```

### Back files call order when seeding

main.rs > lib.rs > commands.rs > each of the (selected) seeders > parser.rs

## License

MIT License

Copyright (c) 2026 Alejandro Guerra (pragmataxis)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Disclaimer

This is an unofficial fan project and is not affiliated with or endorsed by Paradox Interactive. 
Crusader Kings III is a trademark of Paradox Interactive AB.