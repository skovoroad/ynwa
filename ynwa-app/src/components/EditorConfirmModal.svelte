<script lang="ts">
  interface Props {
    open: boolean;
    title: string;
    message: string;
    confirmLabel: string;
    cancelLabel: string;
    testIdPrefix: string;
    onconfirm?: () => void;
    oncancel?: () => void;
  }

  let {
    open,
    title,
    message,
    confirmLabel,
    cancelLabel,
    testIdPrefix,
    onconfirm,
    oncancel,
  }: Props = $props();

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
    data-testid={`${testIdPrefix}-backdrop`}
    role="presentation"
    onclick={handleBackdropClick}
  >
    <div
      class="dialog-card modal-surface modal-editor-confirm"
      data-testid={`${testIdPrefix}-dialog`}
      role="dialog"
      aria-modal="true"
      aria-label={title}
    >
      <h3 class="modal-title">{title}</h3>
      <p class="editor-modal-message">{message}</p>
      <div class="editor-modal-actions">
        <button
          class="btn-ide-primary"
          data-testid={`${testIdPrefix}-confirm-btn`}
          onclick={() => onconfirm?.()}
        >
          {confirmLabel}
        </button>
        <button
          class="btn-ghost"
          data-testid={`${testIdPrefix}-cancel-btn`}
          onclick={() => oncancel?.()}
        >
          {cancelLabel}
        </button>
      </div>
    </div>
  </div>
{/if}
