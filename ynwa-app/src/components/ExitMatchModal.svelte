<script lang="ts">
  import { messages } from '../i18n';

  interface Props {
    open: boolean;
    finished?: boolean;
    onconfirm?: () => void;
    oncancel?: () => void;
  }

  let { open, finished = false, onconfirm, oncancel }: Props = $props();

  function handleBackdropClick(event: MouseEvent) {
    if (event.target === event.currentTarget) {
      oncancel?.();
    }
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="modal-backdrop open"
    data-testid="match-exit-backdrop"
    role="presentation"
    onclick={handleBackdropClick}
  >
    <div
      class="dialog-card modal-surface modal-match-exit"
      data-testid="match-exit-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={messages.match.exitConfirmTitle}
    >
      <h3 class="modal-title">{messages.match.exitConfirmTitle}</h3>
      <p class="match-modal-message">
        {finished
          ? messages.match.exitConfirmFinishedMessage
          : messages.match.exitConfirmMessage}
      </p>
      <div class="match-modal-actions">
        <button
          class="btn-ucl-primary"
          data-testid="match-exit-confirm-btn"
          onclick={() => onconfirm?.()}
        >
          {messages.match.exitConfirm}
        </button>
        <button
          class="btn-ghost btn-ucl-back"
          data-testid="match-exit-cancel-btn"
          onclick={() => oncancel?.()}
        >
          {messages.match.exitCancel}
        </button>
      </div>
    </div>
  </div>
{/if}
