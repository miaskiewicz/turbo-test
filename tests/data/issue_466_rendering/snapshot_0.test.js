import { test, expect } from "vitest";
test("DOM snapshot context remains local", () => {
	expect(document.defaultView.document).toBe(document);
	document.body.innerHTML = "<header class=ready>Ready</header>";
	expect(document.querySelector("header").textContent).toBe("Ready");
});
