export default {
	test: {
		environment: "node",
		include: ["original.test.js", "documents.test.js"],
		maxWorkers: 1,
	},
};
