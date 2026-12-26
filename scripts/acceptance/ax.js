// Reads and clicks the window of a macOS program through the accessibility interface, with JavaScript for Automation.
//
//   osascript -l JavaScript ax.js <action> <bundle identifier> [name] [attempt]
//
//   texts   the name, value and description of every element of the front window, one per line
//   dump    the role, name and state of every element, with its depth, to find out what a window holds
//   click   presses the first enabled button called name that comes after the panel heading whose name holds argv[4]
//           (all of the window when that is empty); answers "clicked", or "none" when there is none
//   expand  presses the button whose name holds name (the heading of a closed panel)

function walk(element, depth, out) {
  const entry = { depth, role: '', name: '', value: '', description: '', enabled: true, element };
  try {
    entry.role = String(element.role());
  } catch (error) {
    // A property that an element lacks stays empty.
  }
  try {
    entry.name = String(element.name() || '');
  } catch (error) {
    // Same.
  }
  try {
    entry.value = String(element.value() || '');
  } catch (error) {
    // Same.
  }
  try {
    entry.description = String(element.description() || '');
  } catch (error) {
    // Same.
  }
  try {
    entry.enabled = Boolean(element.enabled());
  } catch (error) {
    // Same.
  }
  out.push(entry);
  if (depth > 14) return;
  let children = [];
  try {
    children = element.uiElements();
  } catch (error) {
    children = [];
  }
  for (const child of children) walk(child, depth + 1, out);
}

// Opens the panel of a closed heading. The ways to do it are tried in turn, one for each call, because the web view
// accepts only some of them and a heading that is open is skipped before this runs.
function expand(entry, attempt) {
  const way = attempt % 4;
  if (way === 0 || way === 1) {
    // A real click, after scrolling to the heading, which may be below the visible part of the window.
    try {
      entry.element.actions.byName('AXScrollToVisible').perform();
      delay(0.5);
    } catch (error) {
      // A heading that is already visible needs no scrolling.
    }
    if (way === 0) entry.element.click();
    else entry.element.actions.byName('AXPress').perform();
  } else if (way === 2) {
    // The keyboard: focus the heading and press the space key.
    entry.element.focused = true;
    delay(0.3);
    Application('System Events').keyCode(49);
  } else {
    entry.element.value = true;
  }
}

function press(entry) {
  try {
    entry.element.actions.byName('AXPress').perform();
  } catch (error) {
    entry.element.click();
  }
}

function run(argv) {
  const action = argv[0];
  const bundle = argv[1];
  const name = argv[2] || '';
  const events = Application('System Events');
  const found = events.applicationProcesses.whose({ bundleIdentifier: bundle });
  if (found.length === 0) return 'NOPROCESS';
  const program = found[0];
  program.frontmost = true;
  if (program.windows.length === 0) return 'NOWINDOW';
  const entries = [];
  walk(program.windows[0], 0, entries);
  if (action === 'texts') {
    return entries
      .flatMap((e) => [e.name, e.value, e.description])
      .filter((text) => text && text !== 'missing value')
      .join('\n');
  }
  if (action === 'dump') {
    return entries.map((e) => `${' '.repeat(e.depth)}${e.role} | ${e.name} | ${e.value.slice(0, 60)} | ${e.description} | enabled=${e.enabled}`).join('\n');
  }
  const after = argv[4] || '';
  let started = after === '';
  for (const entry of entries) {
    if (!started) {
      if (['AXButton', 'AXDisclosureTriangle'].includes(entry.role) && entry.name.includes(after)) started = true;
      continue;
    }
    const label = [entry.name, entry.description, entry.value];
    // The heading of a panel is a button whose name holds the title and the state.
    // A heading that already shows the triangle of an open panel is left alone, so a repeated call never closes it.
    const matches = action === 'expand' ? label.some((text) => text.includes(name) && !text.includes('\u25BE')) : label.includes(name);
    const role = action === 'expand' ? ['AXButton', 'AXDisclosureTriangle'] : ['AXButton'];
    if (!matches || !role.includes(entry.role) || !entry.enabled) continue;
    if (action === 'expand') expand(entry, Number(argv[3] || 0));
    else press(entry);
    return 'clicked';
  }
  return 'none';
}
