// @vitest-environment node
import { test, expect } from "vitest";
import vm from "node:vm";
test("Node VM context works in a project with enough DOM files for a window snapshot", () => {
	expect(typeof document).toBe("undefined");
	const context = vm.createContext({ value: 21 });
	expect(vm.runInContext("value*2", context)).toBe(42);
	expect(vm.runInContext("typeof document", context)).toBe("undefined");
});
