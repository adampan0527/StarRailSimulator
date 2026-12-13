import { useId, useState } from 'react';
import type { BattleEvent } from './client';
import { av, eventDetail, eventTitle } from './timelineFormat';
export {
  actionName,
  actionNames,
  av,
  damageNames,
  eventDetail,
  eventTitle,
  outcomeNames,
} from './timelineFormat';

const keyEvents = new Set([
  'wave_started',
  'action',
  'weakness_broken',
  'unit_defeated',
  'battle_ended',
]);

export function Timeline({
  events,
  unitName,
}: {
  events: BattleEvent[];
  unitName: (id: string) => string;
}) {
  const titleId = useId();
  const [all, setAll] = useState(false);
  const [selected, setSelected] = useState<number | null>(null);
  const visible = events
    .map((event, index) => ({ event, index }))
    .filter(({ event }) => all || keyEvents.has(event.kind.event));
  const active =
    visible.find(({ index }) => index === selected) ?? visible.at(-1);

  function actors(event: BattleEvent) {
    return [event.source_id, event.target_id]
      .filter((id): id is string => id !== null)
      .map(unitName)
      .join(' → ');
  }

  return (
    <section className="panel timeline" aria-labelledby={titleId}>
      <div className="section-heading">
        <h3 id={titleId}>事件时间轴</h3>
        <span className="tag">{visible.length} 条</span>
      </div>
      {visible.length === 0 ? (
        <p>战斗尚无事件。</p>
      ) : (
        <>
          <div className="event-toolbar">
            <label>
              事件范围
              <select
                value={all ? 'all' : 'key'}
                onChange={(event) => setAll(event.target.value === 'all')}
              >
                <option value="key">关键事件</option>
                <option value="all">全部事件</option>
              </select>
            </label>
            <label>
              定位事件
              <select
                value={active?.index ?? ''}
                onChange={(event) => setSelected(Number(event.target.value))}
              >
                {visible.map(({ event, index }) => (
                  <option key={index} value={index}>
                    {av(event.av_micros)} AV · {eventTitle(event)}{' '}
                    {actors(event)}
                  </option>
                ))}
              </select>
            </label>
          </div>
          {active && (
            <div className="event-detail" role="status">
              <span className="numeric">{av(active.event.av_micros)} AV</span>
              <strong>{eventTitle(active.event)}</strong>
              <span>{actors(active.event)}</span>
              {eventDetail(active.event) && (
                <span>{eventDetail(active.event)}</span>
              )}
            </div>
          )}
        </>
      )}
    </section>
  );
}
