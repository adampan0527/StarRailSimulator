/** Character profile editing form for level, traces, light cone, and relics. */
import { useEffect, useState } from 'react';
import type { CharacterSummary } from '../training/client';
import { CharacterArtwork, CharacterStatGrid } from './CharacterCard';
import { CharacterLightCone, sameLightCone } from './CharacterLightCone';
import { CharacterRelics } from './CharacterRelics';
import { CombatTraitIcon } from './CombatTrait';
import {
  catalogError,
  characters,
  relicSlots,
  statName,
  statValue,
} from './client';
import type {
  Catalog,
  CharacterProfile,
  InventoryItem,
  InventoryLightCone,
  RelicSlot,
} from './client';

export type CharacterEditorData = {
  profile: CharacterProfile;
  inventory: InventoryItem[];
  lightCones: InventoryLightCone[];
};

export function CharacterForm({
  active,
  catalog,
  initial,
  onLock,
}: {
  active: CharacterSummary;
  catalog: Catalog;
  initial: CharacterEditorData;
  onLock: (locked: boolean) => void;
}) {
  const [profile, setProfile] = useState(initial.profile);
  const [items, setItems] = useState(initial.inventory);
  const [lightCones, setLightCones] = useState(initial.lightCones);
  const [draft, setDraft] = useState(profile.edit);
  const [saving, setSaving] = useState(false);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');
  const dirty =
    draft.eidolon !== profile.edit.eidolon ||
    draft.affinitive_eidolon !== profile.edit.affinitive_eidolon ||
    !sameLightCone(draft.light_cone, profile.edit.light_cone) ||
    relicSlots.some(
      ([slot]) => draft.relics[slot] !== profile.edit.relics[slot],
    );

  useEffect(() => {
    onLock(dirty || saving);
    return () => onLock(false);
  }, [dirty, saving, onLock]);

  function equip(slot: RelicSlot, value: number | null) {
    const relics = { ...draft.relics };
    if (value !== null) relics[slot] = value;
    else delete relics[slot];
    setDraft({ ...draft, relics });
    setStatus('');
  }

  async function save() {
    setSaving(true);
    setStatus('');
    setError('');
    try {
      const [updated, inventory, cones] = await characters.save(
        active.id,
        draft,
      );
      setProfile(updated);
      setItems(inventory);
      setLightCones(cones);
      setDraft(updated.edit);
      setStatus('角色配置已保存。');
    } catch (error) {
      setError(catalogError(error));
      const [relics, cones] = await Promise.allSettled([
        characters.inventory(),
        characters.lightConeInventory(),
      ]);
      if (relics.status === 'fulfilled') setItems(relics.value);
      if (cones.status === 'fulfilled') setLightCones(cones.value);
    } finally {
      setSaving(false);
    }
  }

  return (
    <form
      className="character-form"
      onSubmit={(event) => {
        event.preventDefault();
        if (dirty && !saving) void save();
      }}
    >
      <div className="character-identity">
        <CharacterArtwork character={active} />
        <div className="field-stack">
          <p className="muted combat-trait-inline">
            <CombatTraitIcon kind="element" id={active.element} />
            <CombatTraitIcon kind="path" id={active.path} />
            <span>Lv. {profile.level}</span>
          </p>
          <div>
            <p className="muted">角色属性 · 已保存配装</p>
            <CharacterStatGrid
              element={active.element}
              values={profile.stats}
            />
            {Object.keys(profile.trace_bonuses).length > 0 && (
              <details className="trace-bonuses">
                <summary>查看已解锁行迹加成</summary>
                <dl>
                  {Object.entries(profile.trace_bonuses).map(([id, value]) => (
                    <div key={id}>
                      <dt>{statName(catalog, id)}</dt>
                      <dd>+{statValue(id, value)}</dd>
                    </div>
                  ))}
                </dl>
              </details>
            )}
          </div>
        </div>
      </div>
      <fieldset className="character-fields" disabled={saving}>
        <div className="character-eidolons">
          <CharacterLightCone
            catalog={catalog}
            active={active}
            inventory={lightCones}
            saved={profile.edit.light_cone}
            value={draft.light_cone}
            onChange={(light_cone) => {
              setDraft({ ...draft, light_cone });
              setStatus('');
            }}
          />
          <label>
            星魂等级
            <select
              value={draft.eidolon}
              onChange={(event) => {
                setDraft({ ...draft, eidolon: Number(event.target.value) });
                setStatus('');
              }}
            >
              <option value={0}>E0 · 未解锁星魂</option>
              {profile.eidolons.map((eidolon, index) => (
                <option key={index} value={index + 1}>
                  E{index + 1} · {eidolon.name}
                </option>
              ))}
            </select>
          </label>
          <details className="eidolon-details">
            <summary>查看星魂效果</summary>
            <ol>
              {profile.eidolons.map((eidolon, index) => (
                <li key={index}>
                  <strong>{eidolon.name}</strong>{' '}
                  <span className="muted">
                    {draft.eidolon > index ? '已解锁' : '未解锁'}
                  </span>
                  <p>{eidolon.description}</p>
                </li>
              ))}
            </ol>
          </details>
          {profile.special_eidolon && (
            <div className="field-stack">
              <label className="check-label">
                <input
                  type="checkbox"
                  checked={draft.affinitive_eidolon}
                  onChange={(event) => {
                    setDraft({
                      ...draft,
                      affinitive_eidolon: event.target.checked,
                    });
                    setStatus('');
                  }}
                />
                奇缘星魂 · {profile.special_eidolon.name}
              </label>
              <p className="muted">{profile.special_eidolon.description}</p>
            </div>
          )}
        </div>
        <CharacterRelics
          catalog={catalog}
          items={items}
          characterId={active.id}
          equipment={draft.relics}
          onEquip={equip}
        />
      </fieldset>
      <div className="form-actions">
        <button type="submit" disabled={!dirty || saving}>
          {saving ? '正在保存…' : '保存角色配置'}
        </button>
        {dirty && (
          <button
            type="button"
            className="secondary"
            disabled={saving}
            onClick={() => {
              setDraft(profile.edit);
              setError('');
            }}
          >
            还原更改
          </button>
        )}
        <span role="status">{status || (dirty ? '有未保存的更改。' : '')}</span>
      </div>
      {error && <p role="alert">{error}</p>}
    </form>
  );
}
