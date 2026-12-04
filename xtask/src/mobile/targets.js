// Runs axe-core's target-size rule with the platform's minimum as both the
// size a target needs and the space around it that excuses a smaller one,
// and hands back every target the rule fails or cannot judge.
const [minimum, done] = arguments;
axe.configure({
  checks: [
    { id: "target-size", options: { minSize: minimum } },
    { id: "target-offset", options: { minOffset: minimum } },
  ],
});
axe
  .run(document, {
    runOnly: { type: "rule", values: ["target-size"] },
    resultTypes: ["violations", "incomplete"],
  })
  .then(
    (results) =>
      done({
        problems: [...results.violations, ...results.incomplete].flatMap((rule) =>
          rule.nodes.map((node) => ({
            target: node.target.join(" "),
            reason:
              node.failureSummary ||
              node.any.map((check) => check.message).join("; "),
          })),
        ),
      }),
    (error) => done({ error: String(error) }),
  );
