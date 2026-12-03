// @vitest-environment jsdom
import { test, expect } from "vitest";
test("8 created document stream header markup and text", () => {
	const doc = document.implementation.createHTMLDocument("");
	expect(typeof doc.open).toBe("function");
	doc.open();
	doc.write('<header class="ready active"><span>Ready</span></header>');
	doc.close();
	expect(doc.querySelector("header").outerHTML).toBe(
		'<header class="ready active"><span>Ready</span></header>',
	);
	expect(doc.querySelector("header").textContent).toBe("Ready");
});
test("8 iframe document stream", () => {
	const frame = document.createElement("iframe");
	document.body.appendChild(frame);
	try {
		const doc = frame.contentDocument;
		doc.open();
		doc.write('<header class="iframe">Inside</header>');
		doc.close();
		expect(doc.querySelector("header").textContent).toBe("Inside");
		expect(doc.querySelector("header").getAttribute("class")).toBe("iframe");
	} finally {
		frame.remove();
	}
});
