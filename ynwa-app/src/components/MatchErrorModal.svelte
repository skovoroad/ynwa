<script lang="ts">
  import { messages } from '../i18n';

  interface Props {
    open: boolean;
    message: string;
    onclose?: () => void;
  }

  let { open, message, onclose }: Props = $props();

  function handleBackdropClick(event: MouseEvent) {
    if (event.target === event.currentTarget) {
      onclose?.();
    }
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="modal-backdrop open"
    data-testid="match-error-backdrop"
    role="presentation"
    onclick={handleBackdropClick}
  >
    <div
      class="dialog-card modal-surface modal-match-error"
      data-testid="match-error-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={messages.match.errorTitle}
    >
      <h3 class="modal-title">{messages.match.errorTitle}</h3>
      <p class="match-modal-message" data-testid="match-error-message">{message}</p>
      <div class="match-modal-actions">
        <button
          class="btn-ucl-primary"
          data-testid="match-error-close-btn"
          onclick={() => onclose?.()}
        >
          {messages.match.errorClose}
        </button>
      </div>
    </div>
  </div>
{/if}
