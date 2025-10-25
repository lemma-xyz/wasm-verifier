# WASM Verifier

WebAssembly verifier for fflonk proofs, compiled from Rust.

## Prerequisites

- Rust toolchain (install from [rustup.rs](https://rustup.rs/))
- wasm-pack (install with `cargo install wasm-pack`)

## Building

### Quick Build

```bash
# Build for all targets
./build.sh

# Build optimized release version
./build-release.sh
```

### Using npm scripts

```bash
# Build all targets
npm run build

# Build for specific target
npm run build:nodejs   # For Node.js
npm run build:web      # For web browsers
npm run build:bundler  # For webpack/rollup

# Build optimized release
npm run build:release
```

### Manual build

```bash
# Build for web
wasm-pack build --target web --out-dir pkg

# Build for Node.js
wasm-pack build --target nodejs --out-dir pkg

# Build with release optimizations
wasm-pack build --release --target web --out-dir pkg
```

## Usage

### In a Web Browser

```html
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>WASM Verifier Demo</title>
</head>
<body>
    <h1>Fflonk Proof Verifier</h1>
    <button id="verify">Verify Proof</button>
    <div id="result"></div>

    <script type="module">
        import init, { verify_proof, verify_and_get_message } from './pkg/wasm_verifier.js';

        async function run() {
            // Initialize the WASM module
            await init();

            document.getElementById('verify').addEventListener('click', () => {
                const result = verify_proof();
                const message = verify_and_get_message();
                document.getElementById('result').textContent =
                    `Verification result: ${result} - ${message}`;
            });
        }

        run();
    </script>
</body>
</html>
```

### In Node.js

```javascript
const { verify_proof, verify_and_get_message } = require('./pkg/nodejs/wasm_verifier.js');

// Verify proof
const isValid = verify_proof();
console.log('Proof is valid:', isValid);

// Get verification message
const message = verify_and_get_message();
console.log('Verification message:', message);
```

### With a Bundler (webpack, vite, etc.)

```javascript
import init, { verify_proof } from 'wasm-verifier';

async function verifyProof() {
    await init();
    const result = verify_proof();
    console.log('Verification result:', result);
}

verifyProof();
```

## API

### `verify_proof() -> bool`

Verifies a dummy proof against a dummy verification key.

Returns `true` if the proof is valid, `false` otherwise.

### `verify_and_get_message() -> String`

Verifies a proof and returns a human-readable message.

Returns either "Valid proof" or "Mismatching proof and verification key".

## Testing

```bash
# Run WASM tests in headless browser
npm test

# Or use wasm-pack directly
wasm-pack test --headless --firefox
wasm-pack test --headless --chrome
```

## Project Structure

```
wasm-verifier/
├── src/
│   └── lib.rs           # WASM bindings and verification logic
├── pkg/                 # Generated WASM artifacts (after build)
├── Cargo.toml          # Rust dependencies and configuration
├── package.json        # npm configuration and scripts
├── build.sh            # Build script for all targets
├── build-release.sh    # Optimized release build script
└── README.md           # This file
```

## Build Targets

- **web**: For direct use in web browsers with ES modules
- **nodejs**: For use in Node.js applications
- **bundler**: For use with webpack, rollup, or other bundlers
- **no-modules**: For use without ES modules (older browsers)

## Optimization

The release build is optimized for size and performance:

- Link-time optimization (LTO) enabled
- Aggressive size optimization (`opt-level = "z"`)
- Single codegen unit for better optimization
- Debug symbols stripped

## License

MIT
