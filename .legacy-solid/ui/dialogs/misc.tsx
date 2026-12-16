// Сообщение и «Советы дня» (перенос ui/message.slint и ui/tips.slint).

import { Btn, Dialog } from '../kit';
import { send, state } from '../../state';

export function MessageDialog() {
  return (
    <Dialog
      width={440}
      height={190}
      footer={<Btn text="OK" onClick={() => void send('on_message_close')} />}
    >
      <div class="dialog-title">{state.messageTitle}</div>
      <div class="hr" />
      <div class="message-text">{state.messageText}</div>
    </Dialog>
  );
}

export function TipsDialog() {
  return (
    <Dialog
      width={480}
      height={260}
      footer={
        <>
          <Btn text="◀" onClick={() => void send('on_tips_prev')} />
          <span class="muted" style={{ 'font-size': '12px', 'align-self': 'center' }}>
            {state.tipsIndex + 1} из {state.tipsTotal}
          </span>
          <Btn text="▶" onClick={() => void send('on_tips_next')} />
          <span class="spacer" />
          <Btn text="Закрыть" primary onClick={() => void send('on_tips_close')} />
        </>
      }
    >
      <div class="dialog-title">Советы дня</div>
      <div class="hr" />
      <div class="message-text" style={{ background: 'var(--background)', padding: '8px', 'border-radius': '6px', border: '1px solid var(--border)' }}>
        {state.tipsText}
      </div>
    </Dialog>
  );
}
