import type { RefObject } from 'react';
import { CharacterPortrait } from '../characters/CharacterCard';
import { EnemyAvatar } from '../team/EnemyArt';
import { actionName, av } from './Timeline';
import type { CharacterSummary } from './client';
import type { PlannedOrderItem } from './plannedSteps';

export function PlannedOrderList({
  items,
  step,
  orderRef,
  pendingRef,
  unitName,
  profileFor,
  enemyAvatars,
  onSelectStep,
}: {
  items: PlannedOrderItem[];
  step: number;
  orderRef: RefObject<HTMLOListElement | null>;
  pendingRef: RefObject<HTMLLIElement | null>;
  unitName: (id: string) => string;
  profileFor: (id: string) => CharacterSummary | undefined;
  enemyAvatars?: Record<string, string | null>;
  onSelectStep: (target: number) => void;
}) {
  return (
    <aside className="planned-order" aria-label="行动轴顺序">
      <h3>行动轴顺序</h3>
      <ol ref={orderRef}>
        {items.map((item) => {
          if (item.kind === 'aha') {
            return (
              <li
                key={item.key}
                className="planned-order-aha"
                data-complete={item.targetStep <= step || undefined}
              >
                <button
                  type="button"
                  className="planned-step-btn"
                  onClick={() => onSelectStep(item.targetStep)}
                >
                  <span
                    className="planned-step-avatar planned-step-aha-badge"
                    aria-hidden="true"
                  >
                    ★
                  </span>
                  <div className="planned-step-body">
                    <div className="planned-action-heading">
                      <strong>{item.title}</strong>
                      <span className="muted numeric">
                        {av(item.av_micros)} AV
                      </span>
                    </div>
                    <div className="muted">{item.detail}</div>
                  </div>
                </button>
              </li>
            );
          }
          if (item.kind === 'enemy') {
            const avatar = enemyAvatars?.[item.actor_id] ?? null;
            const enemyLabel = unitName(item.actor_id);
            return (
              <li
                key={item.key}
                className="planned-order-enemy"
                data-complete={item.targetStep <= step || undefined}
              >
                <button
                  type="button"
                  className="planned-step-btn"
                  onClick={() => onSelectStep(item.targetStep)}
                >
                  <span className="planned-step-avatar" aria-hidden="true">
                    {avatar ? (
                      <EnemyAvatar file={avatar} />
                    ) : (
                      <span className="planned-step-fallback">
                        {enemyLabel.slice(0, 1)}
                      </span>
                    )}
                  </span>
                  <div className="planned-step-body">
                    <div className="planned-action-heading">
                      <strong>{enemyLabel}</strong>
                      <span className="muted numeric">
                        {av(item.av_micros)} AV
                      </span>
                    </div>
                    <div className="muted">敌方行动</div>
                  </div>
                </button>
              </li>
            );
          }
          const { group, stepIndex: index } = item;
          return (
            <li
              key={item.key}
              ref={index === step ? pendingRef : undefined}
              aria-current={index === step ? 'step' : undefined}
              data-complete={index < step || undefined}
            >
              <button
                type="button"
                className="planned-step-btn"
                onClick={() => onSelectStep(index)}
              >
                <span className="planned-step-avatar" aria-hidden="true">
                  <CharacterPortrait character={profileFor(group.actor_id)} />
                </span>
                <div className="planned-step-body">
                  <div className="planned-action-heading">
                    <strong>
                      <span className="muted numeric">#{index + 1}</span>{' '}
                      {unitName(group.actor_id)}
                    </strong>
                    <span className="muted numeric">
                      {av(group.av_micros)} AV
                    </span>
                  </div>
                  <div>
                    {actionName(group.action, group.actor_id)}
                    {group.count > 1 && ` ×${group.count}`}
                    {group.target_id && ` → ${unitName(group.target_id)}`}
                  </div>
                  {index <= step && (
                    <div className="planned-action-state">
                      {index === step ? '待执行' : '已执行'}
                    </div>
                  )}
                </div>
              </button>
            </li>
          );
        })}
      </ol>
    </aside>
  );
}
