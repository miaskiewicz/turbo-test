import React from "react";
import { afterEach, expect, test } from "vitest";
import { cleanup, render, screen, within } from "@testing-library/react";
afterEach(cleanup);

test("adjacent React text fragments are joined by getByText", () => {
	render(<header>Save {"now"}</header>);
	expect(screen.getByText("Save now").tagName).toBe("HEADER");
});
test("nested text follows testing-library default and custom matcher rules", () => {
	render(
		<header>
			<span>Save</span> now
		</header>,
	);
	expect(screen.queryByText("Save now")).toBeNull();
	expect(
		screen.getByText((_text, node) => node.textContent === "Save now", {
			selector: "header",
		}).tagName,
	).toBe("HEADER");
	expect(screen.getByText("Save", { selector: "span" }).tagName).toBe("SPAN");
});
test("whitespace and nonbreaking-space normalize consistently", () => {
	render(<header>{"  Line\n wrap\t\u00a0space  "}</header>);
	expect(screen.getByText("Line wrap space").tagName).toBe("HEADER");
});
test("HTML entities and Unicode are matched as decoded text", () => {
	render(
		<header
			dangerouslySetInnerHTML={{
				__html: "Caf&eacute; &amp; payroll &#x1F4BC;",
			}}
		/>,
	);
	expect(screen.getByText("Café & payroll 💼").tagName).toBe("HEADER");
	expect(screen.getByText(/cafÉ/i).tagName).toBe("HEADER");
});
test("partial and case-insensitive text matches use matcher options", () => {
	render(<header>Transfer pending</header>);
	expect(screen.getByText("PENDING", { exact: false }).tagName).toBe("HEADER");
});
test("within constrains duplicate text matches to its container", () => {
	render(
		<>
			<header>
				<span>Active</span>
			</header>
			<aside>
				<span>Active</span>
			</aside>
		</>,
	);
	expect(screen.getAllByText("Active")).toHaveLength(2);
	expect(
		within(screen.getByRole("banner")).getByText("Active").parentElement
			.tagName,
	).toBe("HEADER");
});
test("hidden role exclusion differs from raw text lookup", () => {
	render(
		<>
			<button style={{ display: "none" }}>Hidden action</button>
			<button>Visible action</button>
		</>,
	);
	expect(screen.queryByRole("button", { name: "Hidden action" })).toBeNull();
	expect(screen.getByText("Hidden action").tagName).toBe("BUTTON");
	expect(
		screen.getByRole("button", { name: "Visible action" }).textContent,
	).toBe("Visible action");
});
test("label and aria-labelledby produce accessible query matches", () => {
	render(
		<>
			<label htmlFor="employee">
				<span>Employee</span> name
			</label>
			<input id="employee" />
			<h2 id="title">Payroll summary</h2>
			<section aria-labelledby="title">Details</section>
		</>,
	);
	expect(screen.getByLabelText("Employee name").id).toBe("employee");
	expect(
		screen.getByRole("region", { name: "Payroll summary" }).textContent,
	).toBe("Details");
	expect(
		screen.getByRole("heading", { name: "Payroll summary", level: 2 }).id,
	).toBe("title");
});
