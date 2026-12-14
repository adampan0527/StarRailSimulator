import { useEffect, useMemo, useRef, useState } from 'react';
import { CharacterPortrait } from '../characters/CharacterCard';
import { EnemyAvatar } from '../team/EnemyArt';
import { Resource } from './Battle';
import {
  actionName,
  av,
  eventDetail,
  eventTitle,
  outcomeNames,
} from './Timeline';
import type {
  BattleEvent,
  CharacterSummary,
  Command,
  Name,
  PlannedReplay,
  Unit,
} from './client';
import { groupPlannedCommands } from './plannedSteps';
import './planned.css';

const summaryEvents = new Set([
  'damage',
  'weakness_broken',
  'unit_defeated',
  'battle_ended',
]);

const playbackSpeeds = [0.5, 1, 2, 4] as const;
type PlaybackSpeed = (typeof playbackSpeeds)[number];

export function PlannedBattle({
  commands,
  replay,
  names,
  profiles,
  enemyAvatars,
}: {
  commands: Command[];
  replay: PlannedReplay;
  names: Name[];
  profiles: CharacterSummary[];
  enemyAvatars?: Record<string, string | null>;
}) {
  const [step, setStep] = useState(0);
  const [continuous, setContinuous] = useState(false);
  const [speed, setSpeed] = useState<PlaybackSpeed>(1);
  const order = useRef<HTMLOListElement>(null);
  const pending = useRef<HTMLLIElement>(null);
  const { frames, events } = replay;
  const byId = useMemo(
    () => new Map(names.map((entry) => [entry.id, entry])),
    [names],
  );
  const groups = useMemo(
    () => groupPlannedCommands(commands, frames, byId),
    [commands, frames, byId],
  );
  const frameIndex = step === 0 ? 0 : groups[step - 1].endIndex;
  const prevFrameIndex = step <= 1 ? 0 : groups[step - 2].endIndex;
  const frame = frames[frameIndex];
  const next = groups[step];
  const playing = continuous && step < groups.length;

  useEffect(() => {
    if (!playing) return;
    const timer = window.setInterval(
      () => {
        setStep((current) => Math.min(current + 1, groups.length));
      },
      Math.round(1000 / speed),
    );
    return () => window.clearInterval(timer);
  }, [playing, groups.length, speed]);

  useEffect(() => {
    const list = order.current;
    const row = pending.current;
    if (!list || !row) return;
    const viewport = list.getBoundingClientRect();
    const position = row.getBoundingClientRect();
    if (position.top < viewport.top)
      list.scrollTop -= viewport.top - position.top;
    if (position.bottom > viewport.bottom)
      list.scrollTop += position.bottom - viewport.bottom;
  }, [step]);

  const unitName = (id: string) => byId.get(id)?.name ?? id;
  const profileFor = (id: string) =>
    profiles.find((profile) => profile.id === byId.get(id)?.character_id);
  const allSettled = events.slice(frames[0].event_count, frame.event_count);
  const lastSettled =
    step === 0
      ? []
      : events.slice(frames[prevFrameIndex].event_count, frame.event_count);
  const highlights = lastSettled.filter((event) =>
    summaryEvents.has(event.kind.event),
  );
  const summary = highlights.length ? highlights : lastSettled.slice(0, 1);
  const { snapshot } = frame;

  function go(offset: number) {
    setContinuous(false);
    setStep((current) =>
      Math.max(0, Math.min(current + offset, groups.length)),
    );
  }

  const portrait = (unit: Unit) => {
    const character = profileFor(unit.unit_id);
    const enemyAvatar = !unit.is_ally
      ? (enemyAvatars?.[unit.unit_id] ?? null)
      : null;
    const displayName = unitName(unit.unit_id);
    return (
      <li
        key={unit.unit_id}
        data-active={next?.actor_id === unit.unit_id || undefined}
        data-defeated={unit.hp === 0 || undefined}
      >
        <div className="planned-unit-head" title={displayName}>
          {unit.is_ally ? (
            <CharacterPortrait character={character} />
          ) : enemyAvatar ? (
            <EnemyAvatar file={enemyAvatar} />
          ) : (
            <span className="planned-target" aria-hidden="true">
              {displayName.slice(0, 1)}
            </span>
          )}
          <span className="planned-unit-name">{displayName}</span>
          {unit.max_boss_phases && unit.max_boss_phases > 1 && (
            <span className="planned-phase-badge">
              阶段 {unit.boss_phase ?? 1}/{unit.max_boss_phases}
            </span>
          )}
        </div>
        <Resource name="生命" value={unit.hp} max={unit.max_hp} />
        {unit.max_energy_milli > 0 && (
          <Resource
            name="能量"
            value={unit.energy_milli / 1000}
            max={unit.max_energy_milli / 1000}
          />
        )}
        {unit.max_toughness > 0 && (
          <Resource
            name="韧性"
            value={unit.toughness}
            max={unit.max_toughness}
          />
        )}
      </li>
    );
  };

  return (
    <section className="planned-replay" aria-label="方案回放">
      <div className="section-heading">
        <h3>方案回放</h3>
        <p className="numeric">
          第 {snapshot.wave_index + 1} 波 · {av(snapshot.av_micros)} AV · 战技点{' '}
          {snapshot.skill_points} / {snapshot.skill_point_cap ?? 5}
          {snapshot.outcome !== 'ongoing' &&
            ` · ${outcomeNames[snapshot.outcome]} · 有效伤害 ${snapshot.enemy_hp_lost}`}
        </p>
      </div>
      <div className="planned-layout">
        <div className="planned-field" aria-label="战场状态">
          <section className="planned-side planned-enemies" aria-label="敌方">
            <h3>敌方</h3>
            <ul>
              {snapshot.units.filter((unit) => !unit.is_ally).map(portrait)}
            </ul>
          </section>
          <div className="planned-result" role="status">
            <strong>{step === 0 ? '开局状态' : '上一步结果'}</strong>
            {summary.map((event, index) => (
              <Settlement key={index} event={event} unitName={unitName} />
            ))}
          </div>
          <section className="planned-side planned-allies" aria-label="己方">
            <h3>己方</h3>
            <ul>
              {snapshot.units.filter((unit) => unit.is_ally).map(portrait)}
            </ul>
          </section>
        </div>
        <aside className="planned-order" aria-label="行动轴顺序">
          <h3>行动轴顺序</h3>
          <ol ref={order}>
            {groups.map((group, index) => (
              <li
                key={group.key}
                ref={index === step ? pending : undefined}
                aria-current={index === step ? 'step' : undefined}
                data-complete={index < step || undefined}
              >
                <button
                  type="button"
                  className="planned-step-btn"
                  onClick={() => {
                    setContinuous(false);
                    setStep(index);
                  }}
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
            ))}
          </ol>
        </aside>
      </div>
      <div className="form-actions planned-controls">
        <button
          type="button"
          className="secondary"
          disabled={step === 0}
          onClick={() => go(-1)}
        >
          上一步
        </button>
        <button
          type="button"
          onClick={() => {
            if (step === groups.length) setStep(0);
            setContinuous(!playing);
          }}
        >
          {playing ? '暂停播放' : '自动播放'}
        </button>
        <button
          type="button"
          className="secondary"
          disabled={step === groups.length}
          onClick={() => go(1)}
        >
          下一步
        </button>
        <div className="planned-speed" role="group" aria-label="播放速度">
          <span className="muted">速度</span>
          {playbackSpeeds.map((rate) => (
            <button
              key={rate}
              type="button"
              className="choice"
              aria-pressed={speed === rate}
              onClick={() => setSpeed(rate)}
            >
              {rate}x
            </button>
          ))}
        </div>
        <span className="muted numeric">
          已执行 {step} / {groups.length} 步
        </span>
      </div>
      <details className="planned-log">
        <summary>结算记录</summary>
        <ol>
          {allSettled.map((event, index) => (
            <li key={index}>
              <span className="numeric">{av(event.av_micros)} AV · </span>
              <Settlement event={event} unitName={unitName} />
            </li>
          ))}
        </ol>
      </details>
    </section>
  );
}

function Settlement({
  event,
  unitName,
}: {
  event: BattleEvent;
  unitName: (id: string) => string;
}) {
  const actors = [event.source_id, event.target_id]
    .filter((id): id is string => id !== null)
    .map(unitName)
    .join(' → ');
  const detail =
    event.kind.event === 'battle_ended'
      ? outcomeNames[event.kind.detail]
      : eventDetail(event);
  return (
    <span>
      {[eventTitle(event), actors, detail].filter(Boolean).join(' · ')}
    </span>
  );
}
