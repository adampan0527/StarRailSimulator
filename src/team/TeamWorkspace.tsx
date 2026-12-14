import { useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { catalogError, characters } from '../characters/client';
import type {
  Catalog,
  SavedTeam,
  TeamDprReadiness,
  TeamDprScenarioId,
} from '../characters/client';
import { DprResults } from '../training/Dpr';
import { NextGoldDpr } from './NextGoldDpr';
import { TeamBoard } from './TeamBoard';

type Draft = Pick<SavedTeam, 'name' | 'slots'>;

const dprNumber = new Intl.NumberFormat('zh-CN', { maximumFractionDigits: 0 });
const emptyTeam: Draft = { name: '', slots: [null, null, null, null] };

export type FormationSide = 'ally' | 'enemy';

export function TeamWorkspace({
  catalog,
  accountRevision,
  catalogStatus,
  onSaved,
  rosterIssue,
  enemyContent,
  side,
  onSideChange,
}: {
  catalog?: Catalog;
  accountRevision: number;
  catalogStatus: ReactNode;
  onSaved: (team: SavedTeam) => void;
  rosterIssue: string;
  enemyContent: ReactNode;
  side: FormationSide;
  onSideChange: (side: FormationSide) => void;
}) {
  return (
    <div className="team-workspace">
      <div className="side-switcher" role="tablist" aria-label="配置阵营">
        <button
          id="side-tab-ally"
          type="button"
          role="tab"
          className="side-tab"
          aria-selected={side === 'ally'}
          aria-controls="side-panel-ally"
          onClick={() => onSideChange('ally')}
        >
          己方
        </button>
        <button
          id="side-tab-enemy"
          type="button"
          role="tab"
          className="side-tab"
          aria-selected={side === 'enemy'}
          aria-controls="side-panel-enemy"
          onClick={() => onSideChange('enemy')}
        >
          敌方
        </button>
      </div>
      <section className="panel team-board" aria-labelledby="team-title">
        <h2 id="team-title">编队</h2>
        <div
          id="side-panel-ally"
          role="tabpanel"
          aria-labelledby="side-tab-ally"
          className="team-field"
          hidden={side !== 'ally'}
        >
          {catalog ? (
            <NamedTeam
              key={accountRevision}
              catalog={catalog}
              onSaved={onSaved}
              rosterIssue={rosterIssue}
            />
          ) : (
            catalogStatus
          )}
        </div>
        <div
          id="side-panel-enemy"
          role="tabpanel"
          aria-labelledby="side-tab-enemy"
          className="team-field"
          hidden={side !== 'enemy'}
        >
          {enemyContent}
        </div>
      </section>
    </div>
  );
}

function NamedTeam({
  catalog,
  onSaved,
  rosterIssue,
}: {
  catalog: Catalog;
  onSaved: (team: SavedTeam) => void;
  rosterIssue: string;
}) {
  const [selected, setSelected] = useState<string>();
  const [drafts, setDrafts] = useState(() => new Map<string, Draft>());
  const [saving, setSaving] = useState(false);
  const [issue, setIssue] = useState('');
  const [status, setStatus] = useState('');
  const [dprChecking, setDprChecking] = useState(false);
  const [dprValue, setDprValue] = useState<TeamDprReadiness>();
  const [dprError, setDprError] = useState('');
  const [selectedScenario, setSelectedScenario] =
    useState<TeamDprScenarioId>('three');
  const nameInput = useRef<HTMLInputElement>(null);
  const teamId = selected ?? catalog.teams[0]?.id ?? '';
  const saved = catalog.teams.find(({ id }) => id === teamId);
  const { name, slots } = drafts.get(teamId) ?? saved ?? emptyTeam;
  const dirty =
    name !== (saved?.name ?? '') ||
    slots.some((id, position) => id !== (saved?.slots[position] ?? null));
  const locked = saving || dprChecking;
  const canCalculate = Boolean(saved && !dirty && slots.some(Boolean));

  function clearDpr() {
    setDprValue(undefined);
    setDprError('');
  }

  function selectTeam(id: string) {
    setSelected(id);
    setIssue('');
    setStatus('');
    clearDpr();
  }

  function updateDraft(draft: Draft) {
    setDrafts((current) => new Map(current).set(teamId, draft));
    setIssue('');
    setStatus('');
    clearDpr();
  }

  async function checkDpr() {
    if (!canCalculate || locked) return;
    const scrollX = window.scrollX;
    const scrollY = window.scrollY;
    setDprChecking(true);
    setDprError('');
    try {
      const value = await characters.dprReadiness(teamId);
      setDprValue(value);
    } catch (error) {
      setDprError(catalogError(error));
    } finally {
      setDprChecking(false);
      requestAnimationFrame(() => window.scrollTo(scrollX, scrollY));
    }
  }

  async function saveTeam() {
    setSaving(true);
    setIssue('');
    setStatus('');
    try {
      const team = await characters.saveTeam(saved?.id ?? null, name, slots);
      onSaved(team);
      setDrafts((current) => {
        const remaining = new Map(current);
        remaining.delete(teamId);
        return remaining;
      });
      setSelected(team.id);
      setStatus('配队已保存。');
    } catch (error) {
      setIssue(catalogError(error));
    } finally {
      setSaving(false);
    }
  }

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        void saveTeam();
      }}
    >
      <div className="team-controls" role="group" aria-label="配队管理">
        <select
          className="team-select"
          aria-label="已保存配队"
          value={teamId}
          title={saved?.name}
          disabled={locked || catalog.teams.length === 0}
          onChange={(event) => selectTeam(event.target.value)}
        >
          {(!teamId || drafts.has('')) && (
            <option value="">{drafts.has('') ? '未保存配队' : '新配队'}</option>
          )}
          {catalog.teams.map(({ id, name }) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
        <button
          type="button"
          className="secondary"
          disabled={locked || !teamId}
          onClick={() => {
            selectTeam('');
            nameInput.current?.focus();
          }}
        >
          新建配队
        </button>
      </div>
      <label className="team-name">
        配队名称
        <input
          ref={nameInput}
          value={name}
          placeholder="输入配队名称"
          maxLength={48}
          required
          disabled={locked}
          onChange={(event) => updateDraft({ name: event.target.value, slots })}
        />
      </label>
      <TeamBoard
        roster={catalog.characters}
        slots={slots}
        disabled={locked}
        onChange={(slots) => updateDraft({ name, slots })}
      />
      <div className="form-actions">
        <button
          type="submit"
          className="secondary"
          disabled={!dirty || locked || !name.trim()}
        >
          {saving ? '正在保存…' : '保存配队'}
        </button>
        <span role="status">
          {status || (dirty ? '当前配队有未保存的更改。' : '')}
        </span>
      </div>
      {(issue || rosterIssue) && <p role="alert">{issue || rosterIssue}</p>}
      <div className="form-actions">
        <button
          type="button"
          disabled={!canCalculate || saving}
          aria-disabled={!canCalculate || locked}
          aria-busy={dprChecking}
          onClick={() => void checkDpr()}
        >
          {dprChecking ? '正在计算…' : '计算 DPR'}
        </button>
        <span className="muted">固定靶场</span>
      </div>
      {dprValue &&
        (dprValue.scenarios.length > 0 ? (
          (() => {
            const activeScenario =
              dprValue.scenarios.find(
                (entry) => entry.id === selectedScenario,
              ) ?? dprValue.scenarios[0];
            const unitName = (id: string) =>
              catalog.characters.find((character) => character.id === id)
                ?.name ?? id;
            return (
              <div className="dpr-output" aria-busy={dprChecking}>
                <p className="muted">
                  固定靶场模拟（种子 #{dprValue.seed}
                  ），已计入配装静态属性与光锥、遗器战斗触发效果；每次计算使用新的随机种子。
                </p>
                <div
                  className="dpr-scenario-cards"
                  role="tablist"
                  aria-label="靶场目标数切换"
                >
                  {dprValue.scenarios.map((entry) => {
                    const active = entry.id === activeScenario.id;
                    return (
                      <button
                        key={entry.id}
                        type="button"
                        role="tab"
                        className="dpr-scenario-card"
                        aria-selected={active}
                        onClick={() => setSelectedScenario(entry.id)}
                      >
                        <span className="dpr-scenario-header">
                          <strong>{entry.label}</strong>
                          <span className="tag numeric">
                            {entry.target_count} 靶机
                          </span>
                        </span>
                        <strong className="dpr-scenario-rate numeric">
                          {dprNumber.format(entry.result.dpr)}
                          <span className="muted"> / 轮</span>
                        </strong>
                        <span className="dpr-scenario-total muted numeric">
                          前 {entry.result.cycles} 轮总计{' '}
                          {dprNumber.format(entry.result.total_damage)}
                        </span>
                      </button>
                    );
                  })}
                </div>
                <DprResults
                  result={activeScenario.result}
                  unitName={unitName}
                />
                <NextGoldDpr
                  key={`${teamId}:${dprValue.seed}`}
                  teamId={teamId}
                  seed={dprValue.seed}
                  selectedScenario={activeScenario.id}
                  baselineScenarios={dprValue.scenarios}
                  disabled={!canCalculate || locked}
                  unitName={unitName}
                />
              </div>
            );
          })()
        ) : dprValue.result ? (
          <DprResults
            result={dprValue.result}
            unitName={(id) =>
              catalog.characters.find((character) => character.id === id)
                ?.name ?? id
            }
          />
        ) : (
          <p role="status">
            以下角色的当前配置暂不支持固定靶场计算。
            {dprValue.unsupported_characters.join('、')}
          </p>
        ))}
      {dprError && <p role="alert">{dprError}</p>}
    </form>
  );
}
