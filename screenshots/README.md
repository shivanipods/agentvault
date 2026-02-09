# AgentVault Screenshots

Professional screenshots for documentation, demos, and sharing.

## Quick Capture

```bash
cd screenshots
./take-screenshots.sh
```

Follow the prompts to capture:
1. **Overview tab** - Recent agent actions and activity
2. **Password Managers tab** - Connected credential providers
3. **Analytics tab** - Spending charts and insights

## Manual Capture

```bash
# Capture full screen after 5 seconds
screencapture -T 5 screenshot.png

# Capture specific window (interactive selection)
screencapture -i -w screenshot.png
```

## Tips for Best Results

- Use **Analytics tab** for the most impressive visuals
- Ensure mock data is loaded (`node ../examples/mock-data/generate-mock-data.js`)
- Resize window to ~1400x900 for optimal dimensions
- Take screenshots on a clean desktop background

## Share-Ready Assets

### Professional Graphics (Ready Now!)

Pre-made SVG graphics you can use immediately:

- **`social-card.svg`** (1200x630) - Social media card with stats
  - Perfect for: Twitter, LinkedIn, Open Graph previews
  - Features: Logo, tagline, key stats, features list

- **`feature-highlight.svg`** (800x600) - How it works diagram
  - Perfect for: Documentation, blog posts, presentations
  - Shows: 3-step workflow with security features

- **`analytics-preview.svg`** (1400x900) - Full analytics dashboard mockup
  - Perfect for: README hero image, demos, screenshots
  - Shows: Complete analytics UI with real data visualization

### App Screenshots

Run `./take-screenshots.sh` to capture:
- `01-overview.png` - Overview tab
- `02-password-managers.png` - Password Managers tab
- `03-analytics.png` - Analytics dashboard (live data!)

Perfect for:
- GitHub README
- Documentation
- Social media posts
- Blog posts
- Presentations
