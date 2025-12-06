# Agentic Workflow Analysis for the CLI

## 🎯 Executive Summary

Agents primarily interact with the CLI to detect ecosystems and introspect project metadata. Code inspection is a high-cost fallback.

**Typical Agent Workflow:**

* Run `cli /project --json` to gather structured results.
* Inspect source code **only when** CLI results are incomplete, incorrect, or architectural understanding is required.

> **Guiding Question:** *When should an agent inspect code instead of relying on CLI output?*

-----

## 🧠 Decision Framework: CLI vs. Code Inspection

Here are the primary scenarios agents face and the recommended approach for each.

### 1. Validating CLI Results

**Scenario:** "The CLI reports module X as unused. Is that correct?"

* **CLI Action:** Run `cli /project --json | jq '.unused_modules'`.
* **Code Inspection (If needed):** Manually search the project for usages of module X or read the detection plugin's logic to understand *how* it defines "unused."
* **Verdict:** **Start with the CLI.** Only inspect code if results seem incorrect or lack reasoning. This is a low-effort check to catch false positives.

### 2. Debugging CLI Failures

**Scenario:** "Why didn't the CLI detect Python in this repository?"

* **CLI Action:** Run with `--explain` (proposed) to see the trace.
* **Code Inspection (Necessary):** Failures require tracing the CLI's internal logic. This involves inspecting `src/detect/mod.rs`, reviewing the built-in Python plugin definitions, and comparing behavior against test cases.
* **Verdict:** **Code inspection is necessary.** Debugging requires understanding the tool's internal decision flow, which the standard JSON output cannot provide.

### 3. Extending or Modifying the CLI

**Scenario:** "How do I add support for a new ecosystem?" or "How do I validate my new custom plugin?"

* **CLI Action:** Run `--list-plugins` (proposed) to see existing patterns.
* **Code Inspection (Essential):** Development is impossible without reading the code. This includes `ECOSYSTEM_BLUEPRINT.md` for architecture, existing plugin YAMLs for structure, and `src/plugin_loader.rs` for the loading mechanism.
* **Verdict:** **Code inspection is essential.** This is a high-effort development task, not a simple query.

### 4. Discovering Capabilities

**Scenario:** "What ecosystems can this CLI detect?" or "What data can the 'rust' plugin find?"

* **CLI Action:** Use proposed flags like `--list-plugins` or `--inspect-plugin <name>`.
* **Code Inspection (Workaround):** Manually inspect the plugin definition YAML files in the repository.
* **Verdict:** **Use the CLI first.** The CLI *should* be self-describing. Inspecting code is a temporary, high-cost workaround for a missing discovery feature.

-----

## 🔍 Identified Gaps and Recommendations

The current CLI forces agents to inspect code too often. The following gaps were identified:

| Gap | Problem | Recommendation | Impact |
| :--- | :--- | :--- | :--- |
| **Reproducibility** | CLI results aren't traceable (plugins, cache state unknown). | Add `--explain` flag returning a decision trace. | **High** |
| **Filtered Output** | CLI dumps full JSON; agents need scoped data. | Add `--filter-ecosystem`, `--only-failures`, `--confidence>0.8`. | Medium |
| **Health Checks** | No simple way to verify CLI readiness. | Add `--health-check` for plugin, cache, and schema validation. | Medium |
| **Plugin Discovery** | Agents can't see available or active plugins. | Add `--list-plugins` and `--inspect-plugin <name>`. | **High** |
| **Dry-Run Mode** | No safe mode for testing CLI behavior. | Add `--dry-run` and `--validate-only` flags. | Low |

Example diagnostic output for the proposed `--explain` flag:

```json
{
  "command": "cli /project --json",
  "version": "1.2.3",
  "plugins_loaded": ["builtin/rust", "custom/golang_special"],
  "cache_status": "hit (key: ...)",
  "detection_trace": [
    {
      "detector": "rust",
      "status": "success",
      "files_found": ["Cargo.toml", "src/main.rs"],
      "confidence": 0.95,
      "reason": "Found Cargo.toml at root."
    },
    {
      "detector": "python",
      "status": "fail",
      "confidence": 0.10,
      "reason": "No requirements.txt or setup.py found."
    }
  ]
}
```

-----

## 🚀 Recommended CLI Enhancements (Priority Order)

This table prioritizes the features needed to reduce agent reliance on code inspection.

| Priority | Feature | Flag(s) | Benefit |
| :--- | :--- | :--- | :--- |
| **High** | Explain / Decision Trace | `"--explain"` | Provides full transparency for audits and debugging. |
| **High** | Plugin Discovery | `"--list-plugins"`<br>`"--inspect-plugin <name>"` | Makes the CLI self-describing; vital for onboarding. |
| **Medium** | Output Filtering | `"--filter-ecosystem <name>"`<br>`"--only-failures"` | Reduces JSON parsing overhead for agents. |
| **Medium** | Health Check | `"--health-check"` | Allows a simple "ready?" check before running. |
| **Low** | Dry-Run Mode | `"--dry-run"`<br>`"--validate-only"` | Safe testing without side effects (e.g., cache writes). |

-----

## 🏁 Conclusion

The CLI **must be the primary interface** for agents. Code inspection is a **high-cost fallback**, which should only be necessary for deep debugging and new development.

The most critical next step is to enhance the CLI's "self-awareness." By implementing features like `--explain` and `--list-plugins`, we make the CLI a more transparent and reliable partner for automation, significantly reducing the need for agents to read the code.