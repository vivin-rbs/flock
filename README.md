# FLOCK

An experimental artificial flocking simulator built with **Rust and Python**.

FLOCK explores emergent behaviour: simple agents follow a small set of local rules, and coordinated motion appears without a central controller.

## The three rules

- **Separation** — steer away from nearby agents to avoid crowding.
- **Alignment** — match the average heading of nearby agents.
- **Cohesion** — steer toward the local group.

The simulation engine is written in Rust and exposed to Python with [PyO3](https://pyo3.rs/). Python and Pygame handle the interactive visualisation.

## Quick start

You need Python 3.9+, Rust (stable), and a C/C++ build toolchain appropriate for your operating system.

```bash
python -m venv .venv
# Activate the virtual environment, then:
python -m pip install --upgrade pip
python -m pip install maturin
maturin develop
python -m pip install pygame pytest
python examples/run.py
```

On Windows PowerShell, activate with:

```powershell
.venv\Scripts\Activate.ps1
```

## Controls

| Key | Action |
| --- | --- |
| Space | Pause / resume |
| R | Reset the flock |
| T | Toggle motion trails |
| Up / Down | Increase / decrease perception radius |

## Run tests

```bash
maturin develop
python -m pip install pytest
python -m pytest
cargo test
```

## Project layout

```text
flock/
├── src/
│   └── lib.rs          # Rust + PyO3 simulation engine
├── python/
│   └── flock/          # Python package
├── examples/
│   └── run.py          # Pygame visualisation
├── tests/
│   └── test_engine.py
├── Cargo.toml
└── pyproject.toml
```

## Roadmap

- [x] Core separation, alignment, and cohesion rules
- [x] Deterministic initialisation with a seed
- [x] Interactive visualisation and live parameter controls
- [ ] Spatial partitioning for larger flocks
- [ ] Mouse interaction and obstacle avoidance
- [ ] Parameter presets and visual experiments

## License

MIT. See [LICENSE](LICENSE).
