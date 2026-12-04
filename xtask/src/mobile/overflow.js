// Hands back the page's horizontal overflow, the document wider than the
// viewport and every box whose content spills past its sides. Form fields
// scroll their own text, so they are left out.
const viewport = document.documentElement.clientWidth;
const describe = (element) => {
  const parts = [];
  for (let node = element; node && node !== document.body; node = node.parentElement) {
    let part = node.localName;
    if (node.id) {
      part += `#${node.id}`;
    }
    for (const attribute of node.attributes) {
      if (attribute.name.startsWith("data-")) {
        part += `[${attribute.name}="${attribute.value}"]`;
      }
    }
    parts.unshift(part);
    if (node.id) {
      break;
    }
  }
  return parts.join(" > ");
};
const problems = [];
const pageWidth = document.documentElement.scrollWidth;
if (pageWidth > viewport) {
  problems.push({
    target: "html",
    reason: `the page is ${pageWidth}px wide in a ${viewport}px viewport`,
  });
}
for (const element of document.body.querySelectorAll("*")) {
  if (["input", "select", "textarea"].includes(element.localName)) {
    continue;
  }
  const style = getComputedStyle(element);
  if (style.display === "inline" || style.display === "contents" || element.clientWidth === 0) {
    continue;
  }
  if (style.overflowX === "visible" && element.scrollWidth > element.clientWidth + 1) {
    problems.push({
      target: describe(element),
      reason: `content ${element.scrollWidth}px wide in a ${element.clientWidth}px box`,
    });
  }
}
return { problems };
