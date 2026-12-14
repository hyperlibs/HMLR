import { describe, expect, test } from "bun:test";
import fs from "fs";
import path from "path";

describe("HMLR v1.7.0 Repository & Extension Integrity (Zero-Node)", () => {
  test("core .mx manifests and syntax catalogs exist at v1.7.0", () => {
    for (const file of ["MANIFEST.mx", "hmlr.mx", "README.mx", "src/syntax/grammar.mx", "src/diagnostics/codes.mx"]) {
      expect(fs.existsSync(path.resolve(file))).toBe(true);
      const raw = fs.readFileSync(path.resolve(file), "utf8");
      expect(raw).not.toContain("HTMX PRO");
    }
    const manifest = fs.readFileSync(path.resolve("MANIFEST.mx"), "utf8");
    expect(manifest).toContain("version: 1.7.0");
  });

  test("all core .fx source files exist and avoid dynamic eval", () => {
    for (const file of [
      "src/compiler/tokenizer.fx",
      "src/compiler/ast.fx",
      "src/compiler/hir.fx",
      "src/diagnostics/formatter.fx",
    ]) {
      const raw = fs.readFileSync(path.resolve(file), "utf8");
      expect(raw.length).toBeGreaterThan(50);
      expect(raw).not.toContain("eval(");
    }
  });

  test("DevTools extension scripts target HTMX 4, avoid TS syntax, and contain no innerHTML XSS sinks", () => {
    const contentJs = fs.readFileSync(path.resolve("extension/content.js"), "utf8");
    expect(contentJs).toContain("htmx:after:request");
    expect(contentJs).toContain('type="text/mx"');
    expect(contentJs).not.toContain("as any");
    expect(contentJs).not.toContain("12.4");

    for (const panel of ["signals.js", "auditor.js", "spatial.js"]) {
      const code = fs.readFileSync(path.resolve("extension/panels", panel), "utf8");
      expect(code).not.toContain(".innerHTML");
    }

    const manifestJson = JSON.parse(fs.readFileSync(path.resolve("extension/manifest.json"), "utf8"));
    expect(manifestJson.version).toBe("1.7.0");
  });
});
