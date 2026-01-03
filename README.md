# Vikunja Weight Tracker 🦀📊

Rust-based weight tracking visualization tool that pulls data from Vikunja's API and generates progress charts.

Part of the [vikunja-goal-tracker](https://github.com/mkrohn5051/vikunja-goal-tracker) project.

## Features

- 📡 Fetches tasks from Vikunja REST API
- 🔍 Automatically parses weight data from task descriptions
- 📅 Calculates week numbers from completion dates
- 📈 Generates beautiful weight progress charts
- 🦀 Written in Rust for performance and reliability

## Prerequisites

- Rust 1.83+ (`rustup update`)
- Vikunja instance with API access
- System libraries:
  - `libssl-dev` (OpenSSL)
  - `libfontconfig1-dev` (Font rendering)

## Installation
```bash
# Clone the repo
git clone https://github.com/mkrohn5051/vikunja-weight-tracker.git
cd vikunja-weight-tracker

# Install system dependencies (Debian/Ubuntu/Raspberry Pi OS)
sudo apt install libssl-dev libfontconfig1-dev pkg-config -y

# Build
cargo build --release
```

## Configuration

1. **Get Vikunja API token:**
   - Login to Vikunja
   - Settings → API Tokens
   - Create new token

2. **Update `src/main.rs`:**
```rust
   let api_token = "YOUR_API_TOKEN_HERE";
   let vikunja_url = "http://YOUR_VIKUNJA_IP:3456/api/v1";
```

## Usage
```bash
cargo run --release
```

**Output:**
- Connects to Vikunja
- Finds all completed tasks with "weigh" in the title
- Parses weights from descriptions (e.g., "185 lbs" or "184.5")
- Generates `weight_chart.png`

## Task Format

Your Vikunja weigh-in tasks should:
- Have **"weigh"** in the title (e.g., "Sunday Weigh-In")
- Be marked as **done**
- Have weight in description in format:
  - `"185 lbs"`
  - `"184.5"`
  - Any number between 100-400

**The program automatically calculates week numbers from completion dates!**

## Example Output
```
🦀 Vikunja Weight Tracker
========================

📡 Fetching tasks from Vikunja...
✅ Found 148 tasks

📊 Weight entries found:
  Week 0: 185.0 lbs
  Week 1: 184.0 lbs
  Week 2: 183.5 lbs

📈 Generating chart...
✅ Chart saved to: weight_chart.png
```

## Technical Stack

- **reqwest** - HTTP client for Vikunja API
- **serde** / **serde_json** - JSON parsing
- **plotters** - Chart generation
- **chrono** - Date/time handling

## Roadmap

### Phase 1: ✅ Basic Weight Tracking
- [x] API integration
- [x] Weight parsing
- [x] Basic line chart

### Phase 2: 🚧 Enhanced Visualizations
- [ ] Trend lines and projections
- [ ] Goal weight indicators
- [ ] Multiple metric support (body fat %, measurements)
- [ ] Export to different formats (SVG, PDF)

### Phase 3: 🔮 Advanced Features
- [ ] LSTM predictions for weight trends
- [ ] Integration with other Vikunja goal types
- [ ] Web dashboard
- [ ] Automated weekly reports

## Related Projects

- [vikunja-goal-tracker](https://github.com/mkrohn5051/vikunja-goal-tracker) - Main Vikunja setup with Docker Compose and WireGuard

## License

MIT License

## Author

Mike - ML Engineer & Rust Learner 🦀

---

**Built on:** Raspberry Pi 5  
**Last Updated:** January 2025
