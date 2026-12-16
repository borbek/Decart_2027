// Диалог декларации 3-НДФЛ (перенос ui/declaration.slint).

import type { DeclarationDraft } from '../../generated/types';
import { patchOne, send, state } from '../../state';
import { Btn, Check, Dialog } from '../kit';

export function DeclarationDialog() {
  const d = () => state.declarationDraft;
  const setD = (p: Partial<typeof d>) => void patchOne('declarationDraft', { ...d(), ...p });

  const row = (label: string, key: keyof DeclarationDraft, width?: number) => (
    <div class="rowflex">
      <div class="field-label" style={{ 'min-width': '290px' }}>
        {label}
      </div>
      <input
        class="input"
        style={width ? { width: `${width}px`, flex: '0 0 auto' } : undefined}
        value={String(d()[key] ?? '')}
        onInput={(e) => setD({ [key]: e.currentTarget.value } as Partial<typeof d>)}
      />
    </div>
  );

  return (
    <Dialog
      width={780}
      height={640}
      footer={
        <>
          <Btn text="Отмена" onClick={() => void send('on_declaration_cancel')} />
          <Btn text="Сохранить XML (формат 5.20)" onClick={() => void send('on_declaration_save_xml')} />
          <Btn text="Сформировать печатную форму" primary onClick={() => void send('on_declaration_save')} />
        </>
      }
    >
      <div class="dialog-title">Декларация 3-НДФЛ</div>
      <div class="hr" />
      <div class="hint">
        Форма по приказу ФНС России от 20.10.2025 № ЕД-7-11/913@. Генерирует печатную форму
        (титульный лист, Раздел 1, Раздел 2, Приложение 1).
      </div>

      <div class="dialog-body">
        {row('Налоговый период (год):', 'period', 120)}
        {row('Код налогового органа (ИФНС):', 'taxCode')}
        {row('Код по ОКТМО:', 'oktmo')}
        {row('КБК (строка 020 Раздела 1):', 'kbk')}
        {row('Код категории налогоплательщика:', 'category')}
        {row('Статус (1 — резидент, 2 — нерезидент):', 'status', 80)}

        <div class="group-title">Налогоплательщик</div>
        {row('Фамилия:', 'lastname')}
        {row('Имя:', 'firstname')}
        {row('Отчество:', 'middlename')}
        {row('ИНН:', 'inn')}
        {row('Дата рождения (ДД.ММ.ГГГГ):', 'birthDate', 140)}
        {row('Код документа (21 — паспорт):', 'docCode', 80)}
        {row('Серия документа:', 'docSeries')}
        {row('Номер документа:', 'docNumber')}
        {row('Дата выдачи (ДД.ММ.ГГГГ):', 'docDate', 140)}
        {row('Код страны (ОКСМ):', 'country', 80)}
        {row('Номер контактного телефона:', 'phone')}

        <div class="group-title">Источники дохода (Приложение 1)</div>
        <textarea
          class="input"
          style={{ height: '120px' }}
          value={state.declarationSourcesText}
          onInput={(e) => void patchOne('declarationSourcesText', e.currentTarget.value)}
        />
        <div class="hint">
          Формат строки: Наименование;ИНН источника;Код дохода;Сумма;Удержано;КПП. Коды: 2000 — оплата труда,
          1010 — дивиденды, 2400 — аренда, 4800 — иные. КПП (9 цифр) нужен, когда источник — организация.
        </div>
        <div class="rowflex">
          <Btn text="Заполнить сумму дохода из операций за год" onClick={() => void send('on_declaration_fill_income')} />
        </div>

        <div class="group-title">Расчёт налога (Раздел 2)</div>
        {row('Сумма дохода за год (стр. 010):', 'incomeSum')}
        {row('Доходы, не подлежащие налогообложению (стр. 020):', 'nonTaxable')}
        {row('Налоговые вычеты (стр. 040):', 'deduction')}
        <div class="hint">
          Суммы по строкам 080 Приложения 1 берутся из последнего поля строки источника. Налог считается по
          прогрессивной шкале 13/15/18/20/22 %, удержанное вычитается: разница показывает налог к доплате
          или к возврату.
        </div>
        <Check
          text="Заявляю возврат из бюджета (приложение к Разделу 1)"
          checked={d().taxRefund}
          onToggle={(v) => setD({ taxRefund: v })}
        />
        {row('БИК банка (стр. 020 заявления):', 'returnBik')}
        {row('Счёт для возврата (стр. 030 заявления):', 'returnAccount')}
      </div>
    </Dialog>
  );
}
