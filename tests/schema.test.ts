import { readFileSync, readdirSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, it } from "vitest";

const root = new URL("../", import.meta.url);
const schema = JSON.parse(readFileSync(new URL("schemas/inspection-report-v1.schema.json", root), "utf8")) as object;
const reports = readdirSync(new URL("examples/reports/", root)).filter((f) => f.endsWith(".json"));

describe("inspection report schema", () => {
  const ajv = new Ajv2020({ allErrors: true, strict: true });
  const validate = ajv.compile(schema);

  it("has example reports to check", () => {
    expect(reports.length).toBeGreaterThanOrEqual(4);
  });

  it.each(reports)("%s matches the schema", (file) => {
    const report: unknown = JSON.parse(readFileSync(new URL(`examples/reports/${file}`, root), "utf8"));
    const ok = validate(report);
    expect(validate.errors ?? []).toEqual([]);
    expect(ok).toBe(true);
  });

  it("rejects a report with an unknown status", () => {
    const report = JSON.parse(readFileSync(new URL(`examples/reports/${reports[0]}`, root), "utf8")) as Record<
      string,
      unknown
    >;
    expect(validate({ ...report, status: "safe" })).toBe(false);
  });
});
