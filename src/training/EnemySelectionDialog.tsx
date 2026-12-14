import { useEffect, useId, useRef, useState } from 'react';
import { enemies } from '../team/enemyCatalog';
import type { EnemyFormation } from '../team/enemyFormationClient';
import {
  asPeriods,
  buildAsEncounter,
  buildCustomEncounter,
  buildMocEncounter,
  formatCompactHp,
  formatDateRange,
  formatElementList,
  mocPeriods,
} from './endgameData';
import type {
  EndgameNode,
  EnemyPickerTab,
  SelectedEnemyEncounter,
} from './endgameData';
import './endgame-picker.css';

const pickerTabs: { id: EnemyPickerTab; label: string }[] = [
  { id: 'moc', label: '混沌回忆' },
  { id: 'as', label: '末日幻影' },
  { id: 'custom', label: '自定义' },
];

const normalize = (value: string) => value.normalize('NFKC').toLowerCase();

function nodeMatchesQuery(
  periodName: string,
  node: EndgameNode,
  term: string,
): boolean {
  if (!term) return true;
  if (normalize(periodName).includes(term)) return true;
  return node.waves.some((wave) =>
    wave.enemies.some((enemy) => normalize(enemy.name).includes(term)),
  );
}

function NodeCard({
  node,
  selected,
  onClick,
}: {
  node: EndgameNode;
  selected: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className="endgame-node-btn"
      aria-pressed={selected}
      onClick={onClick}
    >
      <div className="endgame-node-head">
        <span>
          {node.label} · Lv.{node.level}
        </span>
        {node.recommendedElements.length > 0 && (
          <span className="muted">
            {formatElementList(node.recommendedElements)}
          </span>
        )}
      </div>
      {node.waves.map((wave) => (
        <div key={wave.wave} className="endgame-wave-line">
          {node.waves.length > 1 && (
            <span className="endgame-wave-tag">第 {wave.wave} 波</span>
          )}
          {wave.enemies.map((enemy) => (
            <div
              key={`${wave.wave}-${enemy.slot}`}
              className="endgame-enemy-row"
            >
              <span>{enemy.name}</span>
              <span className="endgame-hp">
                {formatCompactHp(enemy.stats.singleBarHp)}
                {enemy.phaseCount > 1 ? ` ×${enemy.phaseCount}` : ''}
              </span>
            </div>
          ))}
        </div>
      ))}
    </button>
  );
}

export function EnemySelectionDialog({
  selectedKey,
  initialTab,
  formations,
  formationIssue,
  onSelect,
  onEditCustom,
  onClose,
}: {
  selectedKey?: string;
  initialTab: EnemyPickerTab;
  formations?: EnemyFormation[];
  formationIssue: string;
  onSelect: (encounter: SelectedEnemyEncounter) => void;
  onEditCustom: () => void;
  onClose: () => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const titleId = useId();
  const [tab, setTab] = useState<EnemyPickerTab>(initialTab);
  const [query, setQuery] = useState('');
  const [asDifficulty, setAsDifficulty] = useState(4);
  const term = normalize(query.trim());

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  function switchTab(next: EnemyPickerTab) {
    setTab(next);
    setQuery('');
    listRef.current?.scrollTo(0, 0);
  }

  function pick(encounter: SelectedEnemyEncounter) {
    onSelect(encounter);
    dialog.current?.close();
  }

  const filteredMoc = mocPeriods.filter((period) =>
    period.nodes.some((node) => nodeMatchesQuery(period.name, node, term)),
  );

  const filteredAs = asPeriods.filter((period) => {
    const diff = period.difficulties.find((d) => d.difficulty === asDifficulty);
    return diff
      ? diff.nodes.some((node) => nodeMatchesQuery(period.name, node, term))
      : false;
  });

  const filteredCustom = (formations ?? []).filter((formation) => {
    if (!term) return true;
    if (normalize(formation.name).includes(term)) return true;
    return formation.slots.some((slot) => {
      if (!slot) return false;
      const name = enemies.get(slot.enemy_id)?.name ?? slot.enemy_id;
      return normalize(name).includes(term);
    });
  });

  return (
    <dialog
      ref={dialog}
      className="picker-dialog endgame-picker"
      aria-labelledby={titleId}
      onClose={onClose}
      onClick={(event) => {
        if (event.target === dialog.current) dialog.current?.close();
      }}
    >
      <div className="section-heading">
        <h2 id={titleId}>选择敌方编队</h2>
        <button
          type="button"
          className="secondary"
          onClick={() => dialog.current?.close()}
        >
          关闭
        </button>
      </div>

      <div className="workspace-tabs" role="tablist" aria-label="敌方编队模式">
        {pickerTabs.map(({ id, label }) => (
          <button
            key={id}
            type="button"
            role="tab"
            className="choice"
            aria-selected={tab === id}
            aria-pressed={tab === id}
            onClick={() => switchTab(id)}
          >
            {label}
          </button>
        ))}
      </div>

      <div className="endgame-picker-controls">
        <label className="endgame-search">
          搜索期数或敌人
          <input
            type="search"
            placeholder={
              tab === 'custom' ? '编队名称或敌人名称' : '期数名称或 Boss 名称'
            }
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              listRef.current?.scrollTo(0, 0);
            }}
          />
        </label>
        {tab === 'as' && (
          <label>
            末日难度
            <select
              value={asDifficulty}
              onChange={(event) => {
                setAsDifficulty(Number(event.target.value));
                listRef.current?.scrollTo(0, 0);
              }}
            >
              <option value={4}>难度 4（Lv.90）</option>
              <option value={3}>难度 3（Lv.80）</option>
              <option value={2}>难度 2（Lv.70）</option>
              <option value={1}>难度 1（Lv.60）</option>
            </select>
          </label>
        )}
      </div>

      <div ref={listRef} className="endgame-picker-list" role="tabpanel">
        {tab === 'moc' &&
          (filteredMoc.length > 0 ? (
            filteredMoc.map((period) => (
              <section key={period.groupId} className="endgame-period-card">
                <div className="endgame-period-head">
                  <h3>
                    {period.name} <span className="muted">第 12 层</span>
                  </h3>
                  <span className="muted numeric">
                    {formatDateRange(period.beginTime, period.endTime)}
                  </span>
                </div>
                {period.turbulenceBuff?.desc && (
                  <p className="endgame-period-buff">
                    {period.turbulenceBuff.name}：{period.turbulenceBuff.desc}
                  </p>
                )}
                <div className="endgame-nodes-grid">
                  {period.nodes.map((node) => {
                    const key = `moc:${period.groupId}:${node.node}`;
                    return (
                      <NodeCard
                        key={key}
                        node={node}
                        selected={selectedKey === key}
                        onClick={() => pick(buildMocEncounter(period, node))}
                      />
                    );
                  })}
                </div>
              </section>
            ))
          ) : (
            <p className="muted">没有匹配的混沌回忆第 12 层期数。</p>
          ))}

        {tab === 'as' &&
          (filteredAs.length > 0 ? (
            filteredAs.map((period) => {
              const diff = period.difficulties.find(
                (d) => d.difficulty === asDifficulty,
              );
              if (!diff) return null;
              return (
                <section key={period.groupId} className="endgame-period-card">
                  <div className="endgame-period-head">
                    <h3>
                      {period.name}{' '}
                      <span className="muted">难度 {diff.difficulty}</span>
                    </h3>
                    <span className="muted numeric">
                      {formatDateRange(period.beginTime, period.endTime)}
                    </span>
                  </div>
                  {diff.mazeBuff?.desc && (
                    <p className="endgame-period-buff">
                      {diff.mazeBuff.name}：{diff.mazeBuff.desc}
                    </p>
                  )}
                  <div className="endgame-nodes-grid">
                    {diff.nodes.map((node) => {
                      const key = `as:${period.groupId}:${diff.difficulty}:${node.node}`;
                      return (
                        <NodeCard
                          key={key}
                          node={node}
                          selected={selectedKey === key}
                          onClick={() =>
                            pick(buildAsEncounter(period, diff, node))
                          }
                        />
                      );
                    })}
                  </div>
                </section>
              );
            })
          ) : (
            <p className="muted">没有匹配的末日幻影期数。</p>
          ))}

        {tab === 'custom' && (
          <>
            {formationIssue && <p role="alert">{formationIssue}</p>}
            {filteredCustom.length > 0 ? (
              <div className="endgame-custom-list">
                {filteredCustom.map((formation) => {
                  const key = `custom:${formation.id}`;
                  const slots = formation.slots.flatMap((slot, idx) =>
                    slot
                      ? [
                          {
                            idx,
                            name:
                              enemies.get(slot.enemy_id)?.name ??
                              `敌人 ${slot.enemy_id}`,
                            level: slot.level,
                          },
                        ]
                      : [],
                  );
                  return (
                    <button
                      key={formation.id}
                      type="button"
                      className="endgame-node-btn"
                      aria-pressed={selectedKey === key}
                      onClick={() => pick(buildCustomEncounter(formation))}
                    >
                      <div className="endgame-node-head">
                        <span>{formation.name}</span>
                        <span className="muted">{slots.length} 敌</span>
                      </div>
                      {slots.map(({ idx, name, level }) => (
                        <div key={idx} className="endgame-enemy-row">
                          <span>{name}</span>
                          <span className="muted">Lv.{level}</span>
                        </div>
                      ))}
                    </button>
                  );
                })}
              </div>
            ) : (
              <div>
                <p className="muted">
                  {formations?.length
                    ? '没有匹配的自定义敌方编队。'
                    : '还没有在「编队」页面新建自定义敌方编队。'}
                </p>
                <button
                  type="button"
                  className="secondary"
                  onClick={() => {
                    dialog.current?.close();
                    onEditCustom();
                  }}
                >
                  前往敌方编队
                </button>
              </div>
            )}
          </>
        )}
      </div>
    </dialog>
  );
}
