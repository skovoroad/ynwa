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
    data-testid="editor-error-backdrop"
    role="presentation"
    onclick={handleBackdropClick}
  >
    <div
      class="dialog-card modal-surface modal-editor-error"
      data-testid="editor-error-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={messages.editor.errorTitle}
    >
      <h3 class="modal-title">{messages.editor.errorTitle}</h3>
      <p class="editor-modal-message" data-testid="editor-error-message">
        {message}
      </p>
      <div class="editor-modal-actions">
        <button
          class="btn-ide-primary"
          data-testid="editor-error-close-btn"
          onclick={() => onclose?.()}
        >
          {messages.editor.errorClose}
        </button>
      </div>
    </div>
  </div>
{/if}
