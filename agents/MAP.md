# Project map

- README.md: task IDs and live status. AGENTS.md: claim and append format for all contributors. CLAUDE.md routes to it. CONTRIBUTING.md: scope. SECURITY.md: private disclosure.
- agents/BOARD.md: claims. agents/WORKLOG.md: chronological evidence. `python3 agents/test_progress.py`: isolated fixtures. `.githooks/pre-commit` invokes `agents/progress.py` on the index; `.github/workflows/progress.yml` uses its BASE TIP mode.
- docs/upstreams.json: proposal pins; docs/licenses/: verbatim MIT notices. THIRD_PARTY_NOTICES.md: distribution responsibilities. LICENSE: original work only.
- No implementation, build targets or released artifacts.
