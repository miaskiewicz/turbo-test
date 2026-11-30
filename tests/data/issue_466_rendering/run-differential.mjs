import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	readFileSync,
	readdirSync,
	writeFileSync,
} from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);
const argv = process.argv.slice(2),
	options = {};
assert.equal(argv.length % 2, 0, "options need a value");
for (let index = 0; index < argv.length; index += 2) {
	const key = argv[index];
	assert(
		["--turbo-cli", "--report-dir", "--fixture-dir"].includes(key),
		`unknown option: ${key}`,
	);
	options[key] = argv[index + 1];
}
const cli = path.resolve(
	options["--turbo-cli"] ?? path.join(here, "../../../cli.js"),
);
const fixture = path.resolve(options["--fixture-dir"] ?? here);
const reports = path.resolve(
	options["--report-dir"] ?? path.join(fixture, "reports"),
);
const vitest = path.join(
	path.dirname(require.resolve("vitest/package.json")),
	"vitest.mjs",
);
mkdirSync(reports, { recursive: true });
// The original TLA reproduction needs this directory before either runner starts.
mkdirSync(path.join(fixture, "node_modules"), { recursive: true });
const env = Object.fromEntries(
	Object.entries(process.env).filter(([key]) => !key.startsWith("TURBO_")),
);
Object.assign(env, { CI: "1", NO_COLOR: "1" });

function run(name, entry, args) {
	const report = path.join(reports, `${name}.json`);
	const result = spawnSync(
		process.execPath,
		[entry, ...args, "--reporter", "json", "--outputFile", report],
		{
			cwd: fixture,
			env,
			encoding: "utf8",
			timeout: 120000,
			maxBuffer: 32 * 1024 * 1024,
		},
	);
	writeFileSync(path.join(reports, `${name}.stdout.log`), result.stdout ?? "");
	writeFileSync(path.join(reports, `${name}.stderr.log`), result.stderr ?? "");
	assert.ifError(result.error);
	assert.equal(result.status, 0, `${name}: ${result.stderr}\n${result.stdout}`);
	const data = JSON.parse(readFileSync(report, "utf8"));
	assert.equal(data.success, true, `${name} reported failure`);
	assert.equal(data.numFailedTests, 0);
	assert.equal(data.numPendingTests, 0);
	assert(data.numPassedTests > 0, `${name} ran no tests`);
	return data;
}
function inventory(report) {
	return report.testResults
		.flatMap((file) =>
			file.assertionResults.map((test) => [
				path.relative(fixture, file.name),
				test.fullName,
				test.status,
			]),
		)
		.sort((a, b) => JSON.stringify(a).localeCompare(JSON.stringify(b)));
}
const oracle = run("vitest", vitest, ["run", "--config", "vitest.config.mjs"]);
const native = run("turbo", cli, [
	"--config",
	"vitest.config.mjs",
	"--jobs",
	"2",
]);
assert.deepEqual(
	inventory(native),
	inventory(oracle),
	"different test names, files or outcomes",
);
const files = readdirSync(fixture)
	.filter((name) => /\.test\.(js|jsx)$/.test(name))
	.sort();
const ran = [...new Set(inventory(native).map((row) => row[0]))].sort();
assert.deepEqual(ran, files, "a fixture file was omitted");
const versions = Object.fromEntries(
	[
		"react",
		"react-dom",
		"@testing-library/react",
		"@testing-library/dom",
		"vitest",
		"jsdom",
	].map((name) => [name, require(`${name}/package.json`).version]),
);
const binary = path.join(
	path.dirname(cli),
	"bin",
	`turbo-test-${process.platform}-${process.arch}${process.platform === "win32" ? ".exe" : ""}`,
);
const summary = {
	node: process.version,
	platform: process.platform,
	arch: process.arch,
	scope:
		fixture === here
			? "representative controls for #466, not the reporter's unavailable original suite"
			: "isolated API examples and issue-comment followups for #466",
	versions,
	files: files.length,
	tests: oracle.numPassedTests,
	oraclePassed: oracle.numPassedTests,
	turboPassed: native.numPassedTests,
	identicalInventory: true,
	turboCli: cli,
	nativeBinarySha256: existsSync(binary)
		? createHash("sha256").update(readFileSync(binary)).digest("hex")
		: null,
};
writeFileSync(
	path.join(reports, "summary.json"),
	JSON.stringify(summary, null, 2) + "\n",
);
console.log(JSON.stringify(summary, null, 2));
