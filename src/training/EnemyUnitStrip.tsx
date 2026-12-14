import { EnemyAvatar } from '../team/EnemyArt';
import {
  formatCompactHp,
  formatElementList,
  resolveEnemyAvatar,
} from './endgameData';
import type { EndgameNode } from './endgameData';

export function EnemyUnitChip({
  avatar,
  name,
  level,
  hp,
  phaseCount,
  waveLabel,
}: {
  avatar: string | null;
  name: string;
  level: number;
  hp?: number;
  phaseCount?: number;
  waveLabel?: string;
}) {
  return (
    <div className="endgame-enemy-chip">
      <EnemyAvatar file={avatar} />
      <div className="endgame-enemy-meta">
        <span className="endgame-enemy-name">
          {waveLabel ? `${waveLabel} ` : ''}
          {name}
        </span>
        <span className="endgame-enemy-stats">
          <span className="muted">Lv.{level}</span>
          {hp !== undefined && (
            <span className="endgame-hp">
              {formatCompactHp(hp)}
              {phaseCount && phaseCount > 1 ? ` ×${phaseCount}` : ''}
            </span>
          )}
        </span>
      </div>
    </div>
  );
}

export function EndgameNodeCard({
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
            推荐：{formatElementList(node.recommendedElements)}
          </span>
        )}
      </div>
      {node.waves.map((wave) => (
        <div key={wave.wave} className="endgame-wave-block">
          {node.waves.length > 1 && (
            <span className="endgame-wave-tag">第 {wave.wave} 波</span>
          )}
          <div className="endgame-enemy-strip">
            {wave.enemies.map((enemy) => (
              <EnemyUnitChip
                key={`${wave.wave}-${enemy.slot}`}
                avatar={resolveEnemyAvatar(enemy.monsterId)}
                name={enemy.name}
                level={node.level}
                hp={enemy.stats.singleBarHp}
                phaseCount={enemy.phaseCount}
              />
            ))}
          </div>
        </div>
      ))}
    </button>
  );
}
