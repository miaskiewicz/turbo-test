import { test, expect } from "vitest";
import { createServer } from "node:http";
import { spawn, spawnSync, exec } from "node:child_process";
import { promisify } from "node:util";
import { generateKeyPairSync, sign, verify } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
test("1 loopback fetch including POST", async () => {
	const server = createServer((req, res) => {
		let body = "";
		req.on("data", (d) => (body += d));
		req.on("end", () => res.end(req.method === "POST" ? body : "ok"));
	});
	await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
	try {
		const url = `http://127.0.0.1:${server.address().port}/`;
		expect(await (await fetch(url)).text()).toBe("ok");
		expect(
			await (await fetch(url, { method: "POST", body: "request" })).text(),
		).toBe("request");
	} finally {
		await new Promise((resolve) => server.close(resolve));
	}
});
test("2 spawnSync ignored stdio", () => {
	const result = spawnSync(
		process.execPath,
		["-e", 'process.stdout.write("ignored");process.stderr.write("ignored")'],
		{ stdio: "ignore" },
	);
	expect(result.status).toBe(0);
	expect(result.stdout).toBeNull();
	expect(result.stderr).toBeNull();
});
test("3 P-256 key pair signs and verifies", () => {
	const { privateKey, publicKey } = generateKeyPairSync("ec", {
			namedCurve: "P-256",
		}),
		data = Buffer.from("webhook");
	expect(
		verify("sha256", data, publicKey, sign("sha256", data, privateKey)),
	).toBe(true);
	expect(
		verify(
			"sha256",
			Buffer.from("wrong"),
			publicKey,
			sign("sha256", data, privateKey),
		),
	).toBe(false);
});
test("4 invalid special URL rejected", () => {
	for (const value of ["https://", "http://", "https://:443"]) {
		try {
			new URL(value);
			throw Error("missing rejection");
		} catch (error) {
			expect(error.code).toBe("ERR_INVALID_URL");
		}
	}
});
test("5 filesystem copy/glob/watch", async () => {
	const base = fs.mkdtempSync(path.join(process.cwd(), "probe-fs-"));
	try {
		fs.mkdirSync(path.join(base, "source"));
		fs.writeFileSync(path.join(base, "source/a.txt"), "ok");
		fs.cpSync(path.join(base, "source"), path.join(base, "copy"), {
			recursive: true,
		});
		expect(fs.readFileSync(path.join(base, "copy/a.txt"), "utf8")).toBe("ok");
		expect(fs.globSync("**/*.txt", { cwd: base }).sort()).toEqual([
			"copy/a.txt",
			"source/a.txt",
		]);
		await new Promise((resolve, reject) => {
			let write;
			const watcher = fs.watch(
				path.join(base, "copy/a.txt"),
				(_event, name) => {
					watcher.close();
					clearInterval(write);
					try {
						expect(String(name)).toBe("a.txt");
						resolve();
					} catch (e) {
						reject(e);
					}
				},
			);
			watcher.on("error", reject);
			write = setInterval(
				() => fs.appendFileSync(path.join(base, "copy/a.txt"), "!"),
				10,
			);
		});
	} finally {
		fs.rmSync(base, { recursive: true, force: true });
	}
});
test("6 chdir is usable and restored", () => {
	const cwd = process.cwd(),
		target = fs.mkdtempSync(path.join(cwd, "probe-cwd-"));
	try {
		process.chdir(target);
		expect(process.cwd()).toBe(target);
		fs.writeFileSync("relative", "yes");
		expect(fs.readFileSync("relative", "utf8")).toBe("yes");
	} finally {
		process.chdir(cwd);
		fs.rmSync(target, { recursive: true, force: true });
	}
});
test("7 Response binary body", async () => {
	expect(new TextDecoder().decode(await new Response("ab").arrayBuffer())).toBe(
		"ab",
	);
	expect(
		Array.from(
			new Uint8Array(
				await new Response(new Uint8Array([0, 128, 255])).arrayBuffer(),
			),
		),
	).toEqual([0, 128, 255]);
});
test("9 dynamically imported .mjs TLA with node_modules present", async () => {
	expect(fs.existsSync("node_modules")).toBe(true);
	const module = await import(
		pathToFileURL(path.join(process.cwd(), "scripts/tla.mjs")).href
	);
	expect(module.f()).toBe(1);
});
test("10 child fetches both original large-body boundary sizes", async () => {
	const server = createServer((req, res) =>
		res.end("y".repeat(Number(req.url.slice(1)))),
	);
	await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
	try {
		for (const size of [8388608, 12000000]) {
			const child = spawn(
				process.execPath,
				[
					"-e",
					`fetch('http://127.0.0.1:${server.address().port}/${size}').then(r=>r.text()).then(t=>process.stdout.write(String(t.length)))`,
				],
				{ stdio: ["ignore", "pipe", "inherit"] },
			);
			let output = "";
			child.stdout.on("data", (chunk) => (output += chunk));
			const timer = setTimeout(() => child.kill(), 10000);
			try {
				const code = await new Promise((resolve, reject) => {
					child.on("close", resolve);
					child.on("error", reject);
				});
				expect(code).toBe(0);
				expect(output).toBe(String(size));
			} finally {
				clearTimeout(timer);
			}
		}
	} finally {
		await new Promise((resolve) => server.close(resolve));
	}
}, 20000);
test("11 exec shell pipeline", async () => {
	const result = await promisify(exec)("printf abc | cat", {
		shell: "/bin/sh",
	});
	expect(result.stdout).toBe("abc");
	expect(result.stderr).toBe("");
});
