# v2SRT - Local Subtitle Generator

A fully local desktop application that transcribes audio/video to SRT subtitle files using Whisper, with optional translation via Ollama. Everything runs on your machine -- no data leaves your computer.

## Features

- **Local Transcription** -- Uses whisper.cpp (via whisper-rs) to transcribe audio with accurate timestamps
- **Local Translation** -- Translates subtitles using Ollama with context-aware batching
- **Video/Audio Support** -- Handles MP4, MKV, AVI, WebM, MOV, MP3, WAV, FLAC, OGG, M4A
- **SRT Export** -- Generates properly formatted SRT files
- **Model Management** -- Download and manage Whisper models (tiny to large) from the app
- **Dark UI** -- Clean, modern interface built with vanilla HTML/CSS/JS

## Prerequisites

- [Rust](https://rustup.rs/) (1.70+)
- [Node.js](https://nodejs.org/) (18+)
- [CMake](https://cmake.org/) (for building whisper.cpp)
- [Ollama](https://ollama.ai/) (optional, only needed for translation)

## Setup

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

On first build, FFmpeg will be automatically downloaded by the `ffmpeg-sidecar` crate.

## How It Works

1. **Select a media file** (video or audio)
2. **Choose a Whisper model** (download one if needed -- `base` is a good starting point)
3. **Set source language** (or leave as auto-detect)
4. **Optionally set a target language** for translation (requires Ollama running locally)
5. **Click Generate** -- the app extracts audio via FFmpeg, transcribes with Whisper, optionally translates with Ollama
6. **Export** the generated SRT file

## Architecture

```
Input File → FFmpeg (extract 16kHz mono WAV) → whisper-rs (transcribe) → SRT segments → [ollama-rs (translate)] → SRT file
```

| Component | Technology |
|-----------|-----------|
| Desktop shell | Tauri v2 |
| Frontend | Vanilla HTML/CSS/JS |
| Audio extraction | ffmpeg-sidecar |
| Transcription | whisper-rs (whisper.cpp) |
| Translation | ollama-rs → Ollama |

## Whisper Models

| Model | Size | Quality |
|-------|------|---------|
| tiny | 75 MB | Fast, lower accuracy |
| base | 142 MB | Good balance |
| small | 466 MB | Better accuracy |
| medium | 1.5 GB | High accuracy |
| large-v3-turbo | 1.5 GB | Best quality |

Models are downloaded from HuggingFace and stored in the app's data directory.
