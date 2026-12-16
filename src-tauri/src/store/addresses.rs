//! Репозиторий адресатов: весь SQL по таблице `addresses`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Address;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Address::from_row`].
pub const COLS: &str = "id, name, parent_id, is_sub, COALESCE(notes,''), COALESCE(full_name,''), \
                        COALESCE(number,''), COALESCE(inn,''), COALESCE(korr,''), COALESCE(bik,''), \
                        COALESCE(bank,''), COALESCE(okonh,''), COALESCE(okpo,''), \
                        COALESCE(legal_address,''), COALESCE(phone,''), COALESCE(fax,'')";

/// Репозиторий таблицы `addresses`.
pub struct AddressRepo;

impl Repository for AddressRepo {
    type Item = Address;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Address>> {
        let sql = format!("SELECT {COLS} FROM addresses ORDER BY name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Address::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Address>> {
        let sql = format!("SELECT {COLS} FROM addresses WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Address::from_row).ok())
    }

    fn insert(&self, conn: &Connection, a: &Address) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO addresses (name, parent_id, is_sub, notes, full_name, number, inn, korr, bik, bank, \
             okonh, okpo, legal_address, phone, fax) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
            params![a.name, a.parent_id, a.is_sub as i64, a.notes, a.full_name, a.number, a.inn, a.korr,
                    a.bik, a.bank, a.okonh, a.okpo, a.legal_address, a.phone, a.fax],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, a: &Address) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE addresses SET name=?1, parent_id=?2, is_sub=?3, notes=?4, full_name=?5, number=?6, inn=?7, \
             korr=?8, bik=?9, bank=?10, okonh=?11, okpo=?12, legal_address=?13, phone=?14, fax=?15 WHERE id=?16",
            params![a.name, a.parent_id, a.is_sub as i64, a.notes, a.full_name, a.number, a.inn, a.korr,
                    a.bik, a.bank, a.okonh, a.okpo, a.legal_address, a.phone, a.fax, a.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM addresses WHERE id = ?1", params![id])
    }
}

impl AddressRepo {
    /// Краткий список (id, name) по алфавиту — для комбобоксов.
    pub fn list_summaries(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM addresses ORDER BY name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }

    /// id корневого адресата по имени (для «Относится к»); 0 — нет.
    pub fn resolve_parent(&self, conn: &Connection, name: &str) -> i64 {
        if name.trim().is_empty() {
            return 0;
        }
        conn.query_row(
            "SELECT id FROM addresses WHERE name = ?1 AND parent_id = 0 LIMIT 1",
            params![name.trim()],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
    }

    /// Имя родительского адресата; пустая строка для корня.
    pub fn parent_name(&self, conn: &Connection, parent_id: i64) -> String {
        if parent_id > 0 {
            conn.query_row("SELECT name FROM addresses WHERE id = ?1", params![parent_id], |r| r.get::<_, String>(0))
                .unwrap_or_default()
        } else {
            String::new()
        }
    }
}

/// Снимок/восстановление таблицы `addresses` (механизм «Отменить»).
impl SnapshotTable for AddressRepo {
    type Row = Address;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Address>> {
        let sql = format!("SELECT {COLS} FROM addresses ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Address::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM addresses", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Address]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO addresses (id, name, parent_id, is_sub, notes, full_name, number, inn, korr, bik, \
                 bank, okonh, okpo, legal_address, phone, fax) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![
                    r.id, r.name, r.parent_id, r.is_sub as i64, r.notes, r.full_name, r.number, r.inn,
                    r.korr, r.bik, r.bank, r.okonh, r.okpo, r.legal_address, r.phone, r.fax,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Address]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
