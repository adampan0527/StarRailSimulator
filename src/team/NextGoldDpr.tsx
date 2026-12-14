/** Renders the "+1 gold" (eidolon or signature light cone) DPR comparison panel. */

import { useState } from 'react';
import { catalogError, characters } from '../characters/client';
import type {
  TeamDprScenarioId,
  TeamDprScenarioResult,
  TeamNextGoldDpr,
} from '../characters/client';
import { DprResults, formatDprDelta } from '../training/Dpr';

export function NextGoldDpr({
  teamId,
  seed,
  selectedScenario,
  baselineScenarios,
  disabled,
  unitName,
}: {
  teamId: string;
  seed: number;
  selectedScenario: TeamDprScenarioId;
  baselineScenarios: TeamDprScenarioResult[];
  disabled: boolean;
  unitName: (id: string) => string;
}) {
  const [calculating, setCalculating] = useState(false);
  const [result, setResult] = useState<TeamNextGoldDpr>();
  const [error, setError] = useState('');
  const [selectedOptionId, setSelectedOptionId] = useState<string>();

  const baselineScenario =
    baselineScenarios.find((entry) => entry.id === selectedScenario) ??
    baselineScenarios[0];
  const baselineTotalDamage = baselineScenario?.result.total_damage ?? 0;

  async function calculateNextGold() {
    if (disabled || calculating) return;
    const scrollX = window.scrollX;
    const scrollY = window.scrollY;
    setCalculating(true);
    setError('');
    try {
      const value = await characters.dprNextGold(teamId, seed);
      setResult(value);
      setSelectedOptionId((current) => {
        if (current && value.options.some((opt) => opt.id === current)) {
          return current;
        }
        return (
          value.options.find((opt) => !opt.unavailable_reason)?.id ??
          value.options[0]?.id
        );
      });
    } catch (err) {
      setError(catalogError(err));
    } finally {
      setCalculating(false);
      requestAnimationFrame(() => window.scrollTo(scrollX, scrollY));
    }
  }

  const activeOption =
    result?.options.find((opt) => opt.id === selectedOptionId) ??
    result?.options[0];
  const activeScenario = activeOption
    ? (activeOption.scenarios.find((entry) => entry.id === selectedScenario) ??
      activeOption.scenarios[0])
    : undefined;

  return (
    <div className="dpr-next-gold" aria-busy={calculating}>
      <div className="form-actions">
        <button
          type="button"
          className="secondary"
          disabled={disabled}
          aria-disabled={disabled || calculating}
          onClick={() => void calculateNextGold()}
        >
          {calculating ? '正在计算下一个金…' : '计算下一个金'}
        </button>
        <span className="muted">
          同种子（#{seed}）评估队伍增加 1 金（星魂 +1 或专武）的提升
        </span>
      </div>

      {error && <p role="alert">{error}</p>}

      {result && result.options.length > 0 && (
        <div className="dpr-next-gold-body">
          <div
            className="dpr-next-gold-tabs"
            role="tablist"
            aria-label="下一个金方案切换"
          >
            {result.options.map((option) => {
              const active = option.id === activeOption?.id;
              const matchedScenario = option.scenarios.find(
                (entry) => entry.id === selectedScenario,
              );
              const delta = matchedScenario
                ? formatDprDelta(
                    matchedScenario.result.total_damage,
                    baselineTotalDamage,
                  )
                : null;
              return (
                <button
                  key={option.id}
                  type="button"
                  role="tab"
                  className="dpr-next-gold-tab"
                  aria-selected={active}
                  title={option.detail}
                  onClick={() => setSelectedOptionId(option.id)}
                >
                  <span className="dpr-next-gold-tab-label">
                    {option.tab_label}
                  </span>
                  {delta ? (
                    <span
                      className={`dpr-next-gold-tab-delta numeric ${delta.className}`}
                    >
                      {delta.text}
                    </span>
                  ) : (
                    <span className="dpr-next-gold-tab-delta muted">
                      不可用
                    </span>
                  )}
                </button>
              );
            })}
          </div>

          {activeOption && (
            <div
              className="dpr-next-gold-panel"
              role="tabpanel"
              aria-label={activeOption.tab_label}
            >
              <p className="muted dpr-next-gold-detail">
                {activeOption.detail}
                {baselineScenario && ` · ${baselineScenario.label}`}
              </p>
              {activeOption.unavailable_reason ? (
                <p role="status" className="muted">
                  {activeOption.unavailable_reason}
                </p>
              ) : activeScenario ? (
                <DprResults
                  result={activeScenario.result}
                  baselineTotalDamage={baselineTotalDamage}
                  heading={`${activeOption.tab_label} · DPR 结果`}
                  headingId="dpr-next-gold-result-title"
                  unitName={unitName}
                />
              ) : null}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
