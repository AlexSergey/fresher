import type { Finding, FindingsPage, FindingsQuery } from '../ipc/bindings.generated';

// `get_findings` as the engine answers it, over a list of findings in the order the scan found them: the matching
// findings of the set (those the app can remove unless `set` says `unremovable`), the module and the category, in the
// query's order (`largest`: allocated size, largest first, ties by id),
// from `offset`, at most `limit`, with how many match in all. Shared by the unit tests and the e2e mock.
// The matching findings of each list and query, kept so a long list is filtered once, not once per page.
const matches = new WeakMap<readonly Finding[], Map<string, readonly Finding[]>>();

const matchingOf = (findings: readonly Finding[], query: FindingsQuery): readonly Finding[] => {
  const removable = (query.set ?? 'offered') === 'offered';
  const key = JSON.stringify([removable, query.module, query.category]);
  const known = matches.get(findings) ?? new Map<string, readonly Finding[]>();
  matches.set(findings, known);
  const cached = known.get(key);
  if (cached !== undefined) {
    return cached;
  }
  const matching = findings.filter(
    (finding) =>
      (finding.removability === 'removable') === removable &&
      (query.module === null || finding.module === query.module) &&
      (query.category === null || finding.category === query.category),
  );
  known.set(key, matching);

  return matching;
};

export const pageOf = (findings: readonly Finding[], query: FindingsQuery): FindingsPage => {
  const matching = matchingOf(findings, query);
  const ordered =
    query.order === 'largest'
      ? [...matching].sort((a, b) => b.sizes.allocated - a.sizes.allocated || a.id - b.id)
      : matching;

  return {
    findings: ordered.slice(query.offset, query.offset + query.limit),
    offset: query.offset,
    total: matching.length,
  };
};
