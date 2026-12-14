import type { CharacterSummary } from './client';
import type { OfficialPlanResult } from './officialClient';
import { PlannedBattle } from './PlannedBattle';
import { av } from './Timeline';

export function PlanResultView({
  plan,
  profiles,
  enemyAvatars,
  busy,
  onReplan,
  onReset,
}: {
  plan: OfficialPlanResult;
  profiles: CharacterSummary[];
  enemyAvatars: Record<string, string | null>;
  busy: boolean;
  onReplan: () => void;
  onReset: () => void;
}) {
  const { result, replay, names, seed } = plan;
  const victory = result.victory;

  return (
    <section className="panel" aria-labelledby="plan-result-title">
      <div className="section-heading">
        <h3 id="plan-result-title">智能排轴结果</h3>
        <div className="battle-toolbar">
          <button
            type="button"
            className="secondary"
            disabled={busy}
            onClick={onReplan}
          >
            {busy ? '正在排轴…' : '重新排轴'}
          </button>
          <button
            type="button"
            className="secondary"
            disabled={busy}
            onClick={onReset}
          >
            返回选队
          </button>
        </div>
      </div>

      {victory && replay ? (
        <>
          <div className="battle-summary" role="status">
            <strong>{result.exact ? '最优击杀方案' : '已找到击杀方案'}</strong>
            <span className="numeric">
              <span className="muted">总行动值</span> {av(victory.av_micros)} AV
            </span>
            <span className="numeric">
              <span className="muted">总步数</span> {victory.commands.length} 步
            </span>
            <span className="numeric">
              <span className="muted">搜索节点</span> {result.evaluated} /{' '}
              {result.budget}
            </span>
            <span className="numeric">
              <span className="muted">随机种子</span> {seed}
            </span>
          </div>
          <PlannedBattle
            commands={victory.commands}
            replay={replay}
            names={names}
            profiles={profiles}
            enemyAvatars={enemyAvatars}
          />
        </>
      ) : (
        <div role="status">
          <p>
            未能在当前搜索预算（{result.evaluated} / {result.budget}{' '}
            节点）或回合上限内找到击杀方案。
          </p>
          <p className="muted">
            可调整己方编队、配装或随机种子（当前 {seed}）后重试。
          </p>
        </div>
      )}
    </section>
  );
}
