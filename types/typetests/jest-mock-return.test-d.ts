import { jest, type Mock as ImportedJestMock } from '../jest-globals';
import { vi, type Mock } from '../vitest';

const j = jest.fn((value: number) => value);
const syncJest: void = j.withImplementation(value => value + 1, () => j(1));
const asyncJest: Promise<void> = j.withImplementation(value => value + 1, async () => j(1));
const chainedJest: void = j.mockReturnValue(2).mockClear().withImplementation(value => value, () => {});
const spy: void = jest.spyOn({ method() {} }, 'method').withImplementation(() => {}, () => {});
const imported = null as unknown as ImportedJestMock<() => number>;
const importedReturn: void = imported.withImplementation(() => 1, () => {});

const v = vi.fn((value: number) => value);
const syncVitest: Mock<(value: number) => number> = v.withImplementation(value => value, () => 1);
const asyncVitest: Promise<typeof v> = v.withImplementation(value => value, async () => 1);
void [syncJest, asyncJest, chainedJest, spy, importedReturn, syncVitest, asyncVitest];

const branch: number = j.whenCalledWith(1).mockReturnValue(3)(1);
const chainedBranch: number = j.mockClear().whenCalledWith(1)(1);
j.mock = { calls: [], contexts: [], instances: [], invocationCallOrder: [], results: [] };
void [branch, chainedBranch];
