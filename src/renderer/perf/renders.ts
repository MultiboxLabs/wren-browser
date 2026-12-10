// Counts what React renders, by component, for a performance run built
// with --renders (scripts/perf.ts), which builds the pages unminified, so
// the components keep their names. React tells a DevTools hook of each
// commit, in a production build too, if the hook is there before React
// loads: boot.tsx imports this first. In any other build `__RENDERS__` is
// false, and this installs nothing.

declare const __RENDERS__: boolean;

// What of a fiber the count reads: its kind (`tag`), its component or
// context (`type`), what React did with it (`flags`), its props, its first
// child, the next of its parent's and its parent, and the fiber it was in
// the last commit (`alternate`).
type Fiber = {
  tag: number;
  type: { name?: string; displayName?: string; render?: { name?: string }; type?: { name?: string } } | null;
  flags: number;
  memoizedProps: { value?: unknown } | null;
  child: Fiber | null;
  sibling: Fiber | null;
  return: Fiber | null;
  alternate: Fiber | null;
};

// React's kind of fiber that provides a context.
const CONTEXT_PROVIDER = 10;

// React's flag for a fiber whose component ran in the commit.
const PERFORMED_WORK = 1;

// What was rendered since the last `takeRenders`, and how many times.
const counts = new Map<string, number>();
const add = (counted: string) => counts.set(counted, (counts.get(counted) ?? 0) + 1);

if (__RENDERS__) {
  Object.assign(window, {
    __REACT_DEVTOOLS_GLOBAL_HOOK__: {
      renderers: new Map(),
      supportsFiber: true,
      inject: () => 1,
      onCommitFiberRoot: (_: number, root: { current: Fiber }) => count(root.current, root.current.alternate),
      onCommitFiberUnmount() {},
      onPostCommitFiberRoot() {},
      checkDCE() {}
    }
  });
}

/** The renders counted, by component, since the last call; null without --renders. */
export function takeRenders(): Record<string, number> | null {
  if (!__RENDERS__) return null;
  const taken = Object.fromEntries(counts);
  counts.clear();
  return taken;
}

// Counts `fiber` if its component ran, as it mounted or as it rendered
// again, or if it provides a context whose value changed, which has React
// look through all below it for what reads the context; then its children,
// but not those of a fiber whose children are those of the last commit,
// which React left as they were, as DevTools reads a commit.
function count(fiber: Fiber, previous: Fiber | null) {
  const name = nameOf(fiber);
  if (name && (previous === null || fiber.flags & PERFORMED_WORK)) add(name);
  if (fiber.tag === CONTEXT_PROVIDER && previous && fiber.memoizedProps?.value !== previous.memoizedProps?.value) {
    add(`${contextOf(fiber)} changed`);
  }
  if (previous !== null && fiber.child === previous.child) return;
  for (let child = fiber.child; child; child = child.sibling) count(child, child.alternate);
}

// A context by its name, or else by what its value holds and the three
// components nearest above where it is provided, the nearest first, as a
// library's own component often provides one for the component above it.
function contextOf(provider: Fiber) {
  if (provider.type?.displayName) return provider.type.displayName;
  const value = provider.memoizedProps?.value;
  const holds = Array.isArray(value)
    ? "a list"
    : value && typeof value === "object"
      ? `{${Object.keys(value).slice(0, 4).join(", ")}}`
      : typeof value;
  const above: string[] = [];
  for (let fiber = provider.return; fiber && above.length < 3; fiber = fiber.return) {
    const name = nameOf(fiber);
    if (name) above.push(name);
  }
  return `the context of ${holds} in ${above.join(" < ") || "the page"}`;
}

// The name of the component a fiber runs: a function or class component, a
// memo of a function, or a forwarded ref's; null for anything else, such as
// an element or a memo's own fiber, whose function has its own.
function nameOf({ tag, type }: Fiber): string | null {
  if (tag === 0 || tag === 1 || tag === 15) return type?.displayName || type?.name || "anonymous";
  if (tag === 11) return type?.displayName || type?.render?.name || "forwardRef";
  return null;
}
