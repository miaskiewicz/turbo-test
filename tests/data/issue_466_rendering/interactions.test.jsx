import React, { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { afterEach, expect, test } from "vitest";
import {
	act,
	cleanup,
	fireEvent,
	render,
	screen,
} from "@testing-library/react";
afterEach(cleanup);

function Status() {
	const [ready, setReady] = useState(false);
	return (
		<>
			<header className={ready ? "status ready" : "status pending"}>
				{ready ? "Listo ✅" : "En espera"}
			</header>
			<button onClick={() => setReady(true)}>Confirm</button>
		</>
	);
}

test("real click changes header class and Unicode text", () => {
	const { container } = render(<Status />);
	expect(screen.getByText("En espera").className).toBe("status pending");
	fireEvent.click(screen.getByRole("button", { name: "Confirm" }));
	expect(screen.queryByText("En espera")).toBeNull();
	expect(screen.getByText("Listo ✅").className).toBe("status ready");
	expect(container.innerHTML).toMatch(
		/<header class="status ready">Listo ✅<\/header>/,
	);
});
test("Promise effect update is visible to findByText", async () => {
	function Loader() {
		const [status, setStatus] = useState("Loading");
		useEffect(() => {
			Promise.resolve().then(() => setStatus("Loaded"));
		}, []);
		return <header>{status}</header>;
	}
	render(<Loader />);
	expect((await screen.findByText("Loaded")).tagName).toBe("HEADER");
	expect(screen.queryByText("Loading")).toBeNull();
});
test("effect cleanup prevents stale props from replacing rerendered text", async () => {
	function Loader({ value }) {
		const [state, setState] = useState("Loading");
		useEffect(() => {
			let alive = true;
			Promise.resolve().then(() => {
				if (alive) setState(value);
			});
			return () => {
				alive = false;
			};
		}, [value]);
		return <header>{state}</header>;
	}
	const { rerender } = render(<Loader value="old" />);
	rerender(<Loader value="current" />);
	expect((await screen.findByText("current")).tagName).toBe("HEADER");
	expect(screen.queryByText("old")).toBeNull();
});
test("portal header is queryable and removed on unmount", () => {
	function Portal() {
		return createPortal(
			<header className="portal">Overlay ready</header>,
			document.body,
		);
	}
	const { unmount } = render(<Portal />);
	expect(screen.getByText("Overlay ready").className).toBe("portal");
	unmount();
	expect(screen.queryByText("Overlay ready")).toBeNull();
});
test("removed content is absent and can be mounted again without stale matches", async () => {
	const first = render(<header>First</header>);
	first.unmount();
	expect(screen.queryByText("First")).toBeNull();
	await act(async () => {});
	render(<header>Second</header>);
	expect(screen.getByText("Second").tagName).toBe("HEADER");
	expect(screen.queryByText("First")).toBeNull();
});
