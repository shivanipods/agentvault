# Contributing to AgentVault OpenClaw Skill

Thank you for your interest in contributing!

## Development Setup

1. **Clone AgentVault**
   ```bash
   git clone https://github.com/yourusername/agentvault
   cd agentvault
   ```

2. **Install Dependencies**
   ```bash
   cd agentvault-app
   npm install
   ```

3. **Start AgentVault**
   ```bash
   npm run tauri dev
   ```

4. **Test the Skill**
   ```bash
   cd openclaw-integration
   node test-integration.js
   ```

## Making Changes

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Test thoroughly
5. Commit your changes (`git commit -m 'Add amazing feature'`)
6. Push to your branch (`git push origin feature/amazing-feature`)
7. Open a Pull Request

## Code Style

- Use modern JavaScript (ES6+)
- Add JSDoc comments for functions
- Keep functions focused and small
- Handle errors gracefully

## Testing

Before submitting a PR, ensure:
- [ ] The skill loads without errors
- [ ] Credentials can be retrieved
- [ ] Actions are reported correctly
- [ ] Analytics display properly

## Questions?

Open an issue at [github.com/yourusername/agentvault/issues](https://github.com/yourusername/agentvault/issues)
