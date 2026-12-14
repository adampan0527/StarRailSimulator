import { useEffect, useId, useRef, useState } from 'react';
import { enemies } from '../team/enemyCatalog';
import type { EnemyFormation } from '../team/enemyFormationClient';
import {
  asPeriods,
  buildAsEncounter,
  buildCustomEncounter,
  buildMocEncounter,
  formatPeriodOptionLabel,
  mocPeriods,
} from './endgameData';
import type { EnemyPickerTab, SelectedEnemyEncounter } from './endgameData';
import { EndgameNodeCard, EnemyUnitChip } from './EnemyUnitStrip';
import './endgame-picker.css';

const pickerTabs: { id: EnemyPickerTab; label: string }[] = [
  { id: 'moc', label: '混沌回忆' },
  { id: 'as', label: '末日幻影' },
  { id: 'custom', label: '自定义' },
];

function parseInitialPeriodId(
  selectedKey: string | undefined,
  prefix: 'moc' | 'as',
  fallback: number,
): number {
  if (!selectedKey?.startsWith(`${prefix}:`)) return fallback;
  const parsed = Number(selectedKey.split(':')[1]);
  return Number.isFinite(parsed) ? parsed : fallback;
}

function parseInitialAsDifficulty(selectedKey: string | undefined): number {
  if (!selectedKey?.startsWith('as:')) return 4;
  const parsed = Number(selectedKey.split(':')[2]);
  return parsed >= 1 && parsed <= 4 ? parsed : 4;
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
  const bodyRef = useRef<HTMLDivElement>(null);
  const titleId = useId();
  const [tab, setTab] = useState<EnemyPickerTab>(initialTab);
  const [mocGroupId, setMocGroupId] = useState(() =>
    parseInitialPeriodId(selectedKey, 'moc', mocPeriods[0]?.groupId ?? 0),
  );
  const [asGroupId, setAsGroupId] = useState(() =>
    parseInitialPeriodId(selectedKey, 'as', asPeriods[0]?.groupId ?? 0),
  );
  const [asDifficulty, setAsDifficulty] = useState(() =>
    parseInitialAsDifficulty(selectedKey),
  );
  const [selectedAsBuffs, setSelectedAsBuffs] = useState<
    Record<string, number>
  >({});

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  function switchTab(next: EnemyPickerTab) {
    setTab(next);
    bodyRef.current?.scrollTo(0, 0);
  }

  function pick(encounter: SelectedEnemyEncounter) {
    onSelect(encounter);
    dialog.current?.close();
  }

  const activeMoc =
    mocPeriods.find((period) => period.groupId === mocGroupId) ?? mocPeriods[0];
  const activeAs =
    asPeriods.find((period) => period.groupId === asGroupId) ?? asPeriods[0];
  const activeAsDiff =
    activeAs?.difficulties.find((d) => d.difficulty === asDifficulty) ??
    activeAs?.difficulties[activeAs.difficulties.length - 1];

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

      <div className="endgame-tabs" role="tablist" aria-label="敌方编队模式">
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

      {tab === 'moc' && (
        <div className="endgame-picker-controls">
          <label className="endgame-period-select">
            选择期数（版本与起止日期）
            <select
              value={activeMoc?.groupId ?? ''}
              onChange={(event) => {
                setMocGroupId(Number(event.target.value));
                bodyRef.current?.scrollTo(0, 0);
              }}
            >
              {mocPeriods.map((period) => (
                <option key={period.groupId} value={period.groupId}>
                  {formatPeriodOptionLabel(
                    period.groupId,
                    period.name,
                    period.beginTime,
                    period.endTime,
                  )}
                </option>
              ))}
            </select>
          </label>
        </div>
      )}

      {tab === 'as' && (
        <div className="endgame-picker-controls">
          <label className="endgame-period-select">
            选择期数（版本与起止日期）
            <select
              value={activeAs?.groupId ?? ''}
              onChange={(event) => {
                setAsGroupId(Number(event.target.value));
                bodyRef.current?.scrollTo(0, 0);
              }}
            >
              {asPeriods.map((period) => (
                <option key={period.groupId} value={period.groupId}>
                  {formatPeriodOptionLabel(
                    period.groupId,
                    period.name,
                    period.beginTime,
                    period.endTime,
                  )}
                </option>
              ))}
            </select>
          </label>
          <label className="endgame-difficulty-select">
            末日难度
            <select
              value={asDifficulty}
              onChange={(event) => {
                setAsDifficulty(Number(event.target.value));
                bodyRef.current?.scrollTo(0, 0);
              }}
            >
              <option value={4}>难度 4（Lv.90）</option>
              <option value={3}>难度 3（Lv.80）</option>
              <option value={2}>难度 2（Lv.70）</option>
              <option value={1}>难度 1（Lv.60）</option>
            </select>
          </label>
        </div>
      )}

      <div ref={bodyRef} className="endgame-picker-list" role="tabpanel">
        {tab === 'moc' && activeMoc && (
          <section className="endgame-period-card">
            {activeMoc.turbulenceBuff?.desc && (
              <p className="endgame-period-buff">
                {activeMoc.turbulenceBuff.name}：{activeMoc.turbulenceBuff.desc}
              </p>
            )}
            <div className="endgame-nodes-stack">
              {activeMoc.nodes.map((node) => {
                const key = `moc:${activeMoc.groupId}:${node.node}`;
                return (
                  <EndgameNodeCard
                    key={key}
                    node={node}
                    selected={selectedKey === key}
                    onClick={() => pick(buildMocEncounter(activeMoc, node))}
                  />
                );
              })}
            </div>
          </section>
        )}

        {tab === 'as' && activeAs && activeAsDiff && (
          <section className="endgame-period-card">
            {activeAsDiff.mazeBuff?.desc && (
              <p className="endgame-period-buff">
                {activeAsDiff.mazeBuff.name}：{activeAsDiff.mazeBuff.desc}
              </p>
            )}
            <div className="endgame-nodes-stack">
              {activeAsDiff.nodes.map((node) => {
                const key = `as:${activeAs.groupId}:${activeAsDiff.difficulty}:${node.node}`;
                const choices =
                  node.node === 1
                    ? (activeAs.buffChoices?.node1 ?? [])
                    : (activeAs.buffChoices?.node2 ?? []);
                const buffKey = `${activeAs.groupId}:${node.node}`;
                const chosenId = selectedAsBuffs[buffKey] ?? choices[0]?.id;
                const chosenBuff =
                  choices.find((item) => item.id === chosenId) ??
                  choices[0] ??
                  null;
                return (
                  <div key={key} className="endgame-as-node-group">
                    <EndgameNodeCard
                      node={node}
                      selected={selectedKey === key}
                      onClick={() =>
                        pick(
                          buildAsEncounter(
                            activeAs,
                            activeAsDiff,
                            node,
                            chosenBuff,
                          ),
                        )
                      }
                    />
                    {choices.length > 0 && (
                      <div
                        className="endgame-buff-picker"
                        role="radiogroup"
                        aria-label={`${node.label}终焉公理`}
                      >
                        <span className="endgame-wave-tag">
                          场地增益（终焉公理）
                        </span>
                        <div className="endgame-buff-grid">
                          {choices.map((buff) => (
                            <button
                              key={buff.id}
                              type="button"
                              role="radio"
                              className="endgame-buff-option"
                              aria-checked={chosenBuff?.id === buff.id}
                              onClick={() =>
                                setSelectedAsBuffs((current) => ({
                                  ...current,
                                  [buffKey]: buff.id,
                                }))
                              }
                            >
                              <strong>{buff.name}</strong>
                              <span className="muted">{buff.desc}</span>
                            </button>
                          ))}
                        </div>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </section>
        )}

        {tab === 'custom' && (
          <>
            {formationIssue && <p role="alert">{formationIssue}</p>}
            {formations?.length ? (
              <div className="endgame-nodes-stack">
                {formations.map((formation) => {
                  const key = `custom:${formation.id}`;
                  const slots = formation.slots.flatMap((slot, idx) =>
                    slot
                      ? [
                          {
                            idx,
                            avatar: enemies.get(slot.enemy_id)?.avatar ?? null,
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
                        <span className="muted">{slots.length} 个敌方单位</span>
                      </div>
                      <div className="endgame-enemy-strip">
                        {slots.map(({ idx, avatar, name, level }) => (
                          <EnemyUnitChip
                            key={idx}
                            avatar={avatar}
                            name={name}
                            level={level}
                          />
                        ))}
                      </div>
                    </button>
                  );
                })}
              </div>
            ) : (
              <div>
                <p className="muted">
                  还没有在「编队」页面新建自定义敌方编队。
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
