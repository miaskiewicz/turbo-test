import React from "react";
import { afterEach, expect, test } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";

afterEach(cleanup);

function Header({ active = false, className = "header", label = "Status" }) {
	return (
		<header
			className={
				className === null ? null : `${className}${active ? " active" : ""}`
			}
			data-state={active ? "active" : "ready"}
			aria-label={label}
		>
			<h2>Payroll status</h2>
		</header>
	);
}

test("header class markup matches explicit class and attribute expectations", () => {
	const { container } = render(<Header />);
	expect(container.querySelector("header").outerHTML).toBe(
		'<header class="header" data-state="ready" aria-label="Status"><h2>Payroll status</h2></header>',
	);
	expect(container.innerHTML).toMatch(
		/<header class="header" data-state="ready" aria-label="Status">/,
	);
});
test("header conditional class and attribute rerender stay synchronized", () => {
	const { container, rerender } = render(<Header />),
		header = container.querySelector("header");
	rerender(<Header active />);
	expect(header.className).toBe("header active");
	expect(header.classList.contains("active")).toBe(true);
	expect(header.outerHTML).toMatch(
		/<header class="header active" data-state="active"/,
	);
	rerender(<Header />);
	expect(header.className).toBe("header");
	expect(header.classList.contains("active")).toBe(false);
});
test("header escapes attribute values without changing accessible text", () => {
	const { container } = render(<Header label={'A&B "C"'} />),
		header = container.querySelector("header");
	expect(header.outerHTML).toContain('aria-label="A&amp;B &quot;C&quot;"');
	expect(header.getAttribute("aria-label")).toBe('A&B "C"');
	expect(screen.getByRole("banner", { name: 'A&B "C"' })).toBe(header);
});
test("header absent and empty classes remain different across rerenders", () => {
	const { container, rerender } = render(<Header className={null} />),
		header = container.querySelector("header");
	expect(header.hasAttribute("class")).toBe(false);
	rerender(<Header className="" />);
	expect(header.hasAttribute("class")).toBe(true);
	expect(header.getAttribute("class")).toBe("");
});
test("header class whitespace stays intact while classList uses tokens", () => {
	const value = "header\t ready\nwide";
	const { container } = render(<Header className={value} />),
		header = container.querySelector("header");
	expect(header.getAttribute("class")).toBe(value);
	expect(Array.from(header.classList)).toEqual(["header", "ready", "wide"]);
	expect(container.querySelector("header.ready.wide")).toBe(header);
});
test("header with SVG retains class and case-sensitive SVG attributes", () => {
	const { container } = render(
		<header className="with-icon">
			<svg viewBox="0 0 16 16" className="icon">
				<title>Ready icon</title>
				<path d="M0 0h1v1H0z" />
			</svg>
			Ready
		</header>,
	);
	expect(container.querySelector("svg").outerHTML).toBe(
		'<svg viewBox="0 0 16 16" class="icon"><title>Ready icon</title><path d="M0 0h1v1H0z"></path></svg>',
	);
	expect(container.querySelector("header").className).toBe("with-icon");
	expect(screen.getByText("Ready icon").tagName.toLowerCase()).toBe("title");
});
