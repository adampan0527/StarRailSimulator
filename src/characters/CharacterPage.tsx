import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { CharacterSummary } from '../training/client';
import { CharacterCardBody } from './CharacterCard';
import { CharacterFilters, matchesCharacterTraits } from './CharacterFilters';
import { CharacterForm } from './CharacterForm';
import type { CharacterEditorData } from './CharacterForm';
import { catalogError, characters } from './client';
import type { Catalog } from './client';
import { compareCharacterRelease } from './releaseOrder';

export function CharacterPage({ catalog }: { catalog: Catalog }) {
  const [selected, setSelected] = useState<string>();
  const [query, setQuery] = useState('');
  const [traits, setTraits] = useState({ element: '', path: '' });
  const [locked, setLocked] = useState(false);
  const editorHeading = useRef<HTMLHeadingElement>(null);
  const listPosition = useRef<{ card: HTMLButtonElement; scrollY: number }>(
    null,
  );
  const active = catalog.characters.find((entry) => entry.id === selected);
  const activeId = active?.id;
  const nameFilter = query.trim().toLowerCase();
  const results = catalog.characters
    .filter(
      (entry) =>
        entry.name.toLowerCase().includes(nameFilter) &&
        matchesCharacterTraits(entry, traits),
    )
    .sort(compareCharacterRelease);

  useLayoutEffect(() => {
    if (activeId) {
      editorHeading.current?.focus({ preventScroll: true });
      window.scrollTo(0, 0);
    } else if (listPosition.current) {
      const { card, scrollY } = listPosition.current;
      card.focus({ preventScroll: true });
      window.scrollTo(0, scrollY);
      listPosition.current = null;
    }
  }, [activeId]);

  return (
    <>
      <section
        className="panel"
        aria-labelledby="characters-title"
        hidden={!!active}
      >
        <div className="section-heading">
          <div>
            <h2 id="characters-title">角色列表</h2>
            <p className="muted" role="status">
              {results.length
                ? `${results.length} 个角色`
                : catalog.characters.length
                  ? '没有符合条件的角色。'
                  : '角色目录为空。'}
            </p>
          </div>
          <label className="character-search">
            搜索角色
            <input
              type="search"
              value={query}
              placeholder="输入角色名称"
              onChange={(event) => setQuery(event.target.value)}
            />
          </label>
        </div>
        {catalog.characters.length > 0 && (
          <CharacterFilters
            roster={catalog.characters}
            value={traits}
            onChange={setTraits}
          />
        )}
        {results.length > 0 && (
          <ul className="character-roster" role="list">
            {results.map((entry) => (
              <li key={entry.id}>
                <button
                  className="choice character-roster-card"
                  type="button"
                  onClick={(event) => {
                    listPosition.current = {
                      card: event.currentTarget,
                      scrollY: window.scrollY,
                    };
                    setSelected(entry.id);
                  }}
                >
                  <CharacterCardBody character={entry} />
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
      {active && (
        <section className="panel" aria-labelledby="character-editor-title">
          <div className="section-heading">
            <h2 id="character-editor-title" ref={editorHeading} tabIndex={-1}>
              {active.name} · 角色配置
            </h2>
            <button
              type="button"
              className="secondary"
              disabled={locked}
              onClick={() => setSelected(undefined)}
            >
              返回角色列表
            </button>
          </div>
          <CharacterEditor
            key={active.id}
            active={active}
            catalog={catalog}
            onLock={setLocked}
          />
        </section>
      )}
    </>
  );
}

function CharacterEditor({
  active,
  catalog,
  onLock,
}: {
  active: CharacterSummary;
  catalog: Catalog;
  onLock: (locked: boolean) => void;
}) {
  const [loaded, setLoaded] = useState<CharacterEditorData>();
  const [issue, setIssue] = useState('');
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let canceled = false;
    void Promise.all([
      characters.profile(active.id),
      characters.inventory(),
      characters.lightConeInventory(),
    ])
      .then(([profile, inventory, lightCones]) => {
        if (!canceled) setLoaded({ profile, inventory, lightCones });
      })
      .catch((error: unknown) => {
        if (!canceled) setIssue(catalogError(error));
      });
    return () => {
      canceled = true;
    };
  }, [active.id, attempt]);

  if (issue)
    return (
      <div>
        <p role="alert">{issue}</p>
        <button
          type="button"
          onClick={() => {
            setIssue('');
            setAttempt(attempt + 1);
          }}
        >
          重试
        </button>
      </div>
    );
  if (!loaded) return <p role="status">正在读取角色档案…</p>;
  return (
    <CharacterForm
      active={active}
      catalog={catalog}
      initial={loaded}
      onLock={onLock}
    />
  );
}
