import { useEffect, useMemo, useState } from 'react';
import { LightConeRank } from './CharacterLightCone';
import { CombatTraitFilter } from './CombatTrait';
import { LightConeCard } from './LightConeCard';
import { LightConeCatalogPicker } from './LightConeCatalogPicker';
import { catalogError, characters } from './client';
import type { Catalog, InventoryLightCone, LightCone } from './client';
import { compareInventoryLightCones } from './releaseOrder';

const pageSize = 24;

export function LightConePage({ catalog }: { catalog: Catalog }) {
  const [items, setItems] = useState<InventoryLightCone[]>();
  const [editing, setEditing] = useState<InventoryLightCone | 'new'>();
  const [issue, setIssue] = useState('');
  const [status, setStatus] = useState('');
  const [attempt, setAttempt] = useState(0);
  const [path, setPath] = useState('');
  const [page, setPage] = useState(0);
  const eligibleItems = useMemo(() => {
    const definitions = new Map(
      catalog.light_cones.map((cone) => [cone.default.data_id, cone]),
    );
    return (
      items
        ?.map((item) => ({ ...item, data: definitions.get(item.cone.data_id) }))
        .filter((item) => (item.data?.rarity ?? 0) >= 4)
        .sort(compareInventoryLightCones) ?? []
    );
  }, [catalog.light_cones, items]);
  const pathOptions = useMemo(
    () =>
      catalog.light_cones
        .filter((cone) => cone.rarity >= 4)
        .map((cone) => cone.path),
    [catalog.light_cones],
  );
  const filteredItems = useMemo(
    () =>
      path
        ? eligibleItems.filter((item) => item.data?.path === path)
        : eligibleItems,
    [eligibleItems, path],
  );
  const pageCount = Math.ceil(filteredItems.length / pageSize);
  const currentPage = Math.min(page, Math.max(0, pageCount - 1));
  const visibleItems = filteredItems.slice(
    currentPage * pageSize,
    (currentPage + 1) * pageSize,
  );

  useEffect(() => {
    let canceled = false;
    void characters
      .lightConeInventory()
      .then((inventory) => {
        if (!canceled) setItems(inventory);
      })
      .catch((error: unknown) => {
        if (!canceled) setIssue(catalogError(error));
      });
    return () => {
      canceled = true;
    };
  }, [attempt]);

  function edit(item: InventoryLightCone | 'new') {
    setEditing(item);
    setStatus('');
  }

  return (
    <section className="panel" aria-labelledby="light-cone-title">
      <div className="section-heading">
        <div>
          <h2 id="light-cone-title">我的光锥库</h2>
          {items && (
            <span className="relic-inventory-count muted">
              {eligibleItems.length} 件光锥（已隐藏三星）
            </span>
          )}
        </div>
        {items && !editing && (
          <button type="button" onClick={() => edit('new')}>
            录入光锥
          </button>
        )}
      </div>
      {issue && (
        <div>
          <p role="alert">{issue}</p>
          <button
            type="button"
            className="secondary"
            onClick={() => {
              setIssue('');
              setAttempt(attempt + 1);
            }}
          >
            重试
          </button>
        </div>
      )}
      {!items && !issue && <p role="status">正在读取光锥库…</p>}
      {eligibleItems.length > 0 && (
        <div className="light-cone-filters">
          <CombatTraitFilter
            kind="path"
            options={pathOptions}
            value={path}
            disabled={editing !== undefined}
            onChange={(nextPath) => {
              setPath(nextPath);
              setPage(0);
            }}
          />
        </div>
      )}
      {editing && (
        <LightConeEditor
          catalog={catalog}
          item={editing === 'new' ? undefined : editing}
          onCancel={() => setEditing(undefined)}
          onSaved={(inventory, message) => {
            setItems(inventory);
            setPage(currentPage);
            setStatus(message);
            setEditing(undefined);
          }}
        />
      )}
      <p className="muted" role="status">
        {status}
      </p>
      {items && eligibleItems.length === 0 && !editing && (
        <p className="muted">
          当前没有四星或五星光锥。录入你实际持有的光锥，即可在「角色」页装备。
        </p>
      )}
      {eligibleItems.length > 0 && (
        <div className="section-heading relic-results-heading">
          <p className="muted" role="status">
            {filteredItems.length
              ? `筛选结果 ${filteredItems.length} 件`
              : '没有符合筛选的光锥。'}
          </p>
          {pageCount > 1 && (
            <nav className="relic-pages" aria-label="光锥分页">
              <button
                type="button"
                className="secondary"
                disabled={currentPage === 0 || editing !== undefined}
                onClick={() => setPage(currentPage - 1)}
              >
                上一页
              </button>
              <select
                aria-label="跳转到光锥页码"
                value={currentPage}
                disabled={editing !== undefined}
                onChange={(event) => setPage(Number(event.target.value))}
              >
                {Array.from({ length: pageCount }, (_, index) => (
                  <option key={index} value={index}>
                    第 {index + 1} / {pageCount} 页
                  </option>
                ))}
              </select>
              <button
                type="button"
                className="secondary"
                disabled={
                  currentPage + 1 === pageCount || editing !== undefined
                }
                onClick={() => setPage(currentPage + 1)}
              >
                下一页
              </button>
            </nav>
          )}
        </div>
      )}
      {visibleItems.length > 0 && (
        <ul className="light-cone-results">
          {visibleItems.map((item) => {
            const owner = catalog.characters.find(
              ({ id }) => id === item.owner_id,
            )?.name;
            return (
              <li key={item.id}>
                <button
                  type="button"
                  className="light-cone-card-button"
                  disabled={editing !== undefined}
                  aria-description={`编辑光锥 #${item.id}`}
                  title={`编辑光锥 #${item.id}`}
                  onClick={() => edit(item)}
                >
                  <LightConeCard data={item.data} dataId={item.cone.data_id}>
                    Lv. {item.cone.level} · S{item.cone.superimposition} · #
                    {item.id} · {owner ?? item.owner_id ?? '未装备'}
                  </LightConeCard>
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}

function LightConeEditor({
  catalog,
  item,
  onCancel,
  onSaved,
}: {
  catalog: Catalog;
  item?: InventoryLightCone;
  onCancel: () => void;
  onSaved: (items: InventoryLightCone[], message: string) => void;
}) {
  const [cone, setCone] = useState<LightCone | null>(item?.cone ?? null);
  const [picking, setPicking] = useState(false);
  const [busy, setBusy] = useState(false);
  const [issue, setIssue] = useState('');
  const [confirmDelete, setConfirmDelete] = useState(false);
  const data = catalog.light_cones.find(
    (entry) => entry.default.data_id === cone?.data_id,
  );

  async function submit(
    operation: () => Promise<InventoryLightCone[]>,
    message: string,
  ) {
    setBusy(true);
    setIssue('');
    try {
      onSaved(await operation(), message);
    } catch (error) {
      setIssue(catalogError(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <form
        className="inventory-form"
        onSubmit={(event) => {
          event.preventDefault();
          if (cone && !confirmDelete && !busy)
            void submit(
              () => characters.saveLightCone(item?.id ?? null, cone),
              '光锥已保存。',
            );
        }}
      >
        <h3>{item ? `编辑光锥 #${item.id}` : '录入持有的光锥'}</h3>
        <fieldset className="field-stack" disabled={busy || confirmDelete}>
          <button
            type="button"
            className="choice light-cone-preview"
            aria-haspopup="dialog"
            onClick={() => setPicking(true)}
          >
            <strong>选择光锥</strong>
            {cone && <LightConeCard data={data} dataId={cone.data_id} />}
          </button>
          {cone && (
            <div className="equipment-grid">
              <LightConeRank
                value={cone.superimposition}
                onChange={(superimposition) =>
                  setCone({ ...cone, superimposition })
                }
              />
              <label>
                等级
                <input
                  type="number"
                  required
                  min={1}
                  max={80}
                  value={Number.isNaN(cone.level) ? '' : cone.level}
                  onChange={(event) =>
                    setCone({ ...cone, level: event.target.valueAsNumber })
                  }
                />
              </label>
              <label>
                突破阶段
                <select
                  value={cone.ascension}
                  onChange={(event) =>
                    setCone({ ...cone, ascension: Number(event.target.value) })
                  }
                >
                  {Array.from({ length: 7 }, (_, stage) => (
                    <option key={stage} value={stage}>
                      {stage} 阶
                    </option>
                  ))}
                </select>
              </label>
            </div>
          )}
        </fieldset>
        <div className="form-actions">
          {confirmDelete && item ? (
            <>
              <span>删除光锥 #{item.id}？</span>
              <button
                type="button"
                disabled={busy}
                onClick={() =>
                  void submit(
                    () => characters.deleteLightCone(item.id),
                    '光锥已删除。',
                  )
                }
              >
                确认删除
              </button>
              <button
                type="button"
                className="secondary"
                disabled={busy}
                onClick={() => {
                  setConfirmDelete(false);
                  setIssue('');
                }}
              >
                返回编辑
              </button>
            </>
          ) : (
            <>
              <button type="submit" disabled={!cone || busy}>
                {busy ? '正在保存…' : '保存光锥'}
              </button>
              <button
                type="button"
                className="secondary"
                disabled={busy}
                onClick={onCancel}
              >
                取消
              </button>
              {item && !item.owner_id && (
                <button
                  type="button"
                  className="secondary"
                  disabled={busy}
                  onClick={() => setConfirmDelete(true)}
                >
                  删除
                </button>
              )}
              {item?.owner_id && (
                <span className="muted">卸下后可以删除这件光锥。</span>
              )}
            </>
          )}
        </div>
        {issue && <p role="alert">{issue}</p>}
      </form>
      {picking && (
        <LightConeCatalogPicker
          cones={catalog.light_cones}
          selectedId={cone?.data_id}
          onSelect={({ default: selected }) => {
            if (cone?.data_id === selected.data_id) return;
            setCone(
              item?.cone.data_id === selected.data_id ? item.cone : selected,
            );
          }}
          onClose={() => setPicking(false)}
        />
      )}
    </>
  );
}
