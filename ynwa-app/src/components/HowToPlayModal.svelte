<script lang="ts">
  import { messages } from '../i18n';
  import OverviewSvg from './guide/OverviewSvg.svelte';
  import FormationSvg from './guide/FormationSvg.svelte';
  import HandlersSvg from './guide/HandlersSvg.svelte';
  import MatchSvg from './guide/MatchSvg.svelte';

  interface Props {
    open: boolean;
    onclose?: () => void;
  }

  let { open, onclose }: Props = $props();

  const slides = messages.howToPlay.slides;
  const total = slides.length;
  const dotIndexes = Array.from({ length: total }, (_, index) => index);

  let slide = $state(0);

  $effect(() => {
    if (open) {
      slide = 0;
    }
  });

  function close() {
    onclose?.();
  }

  function prev() {
    if (slide > 0) {
      slide -= 1;
    }
  }

  function next() {
    if (slide < total - 1) {
      slide += 1;
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!open) {
      return;
    }
    if (event.key === 'ArrowLeft') {
      prev();
    } else if (event.key === 'ArrowRight') {
      next();
    } else if (event.key === 'Escape') {
      close();
    }
  }

  function handleBackdropClick(event: MouseEvent) {
    if (event.target === event.currentTarget) {
      close();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="modal-backdrop open"
    data-testid="guide-backdrop"
    role="presentation"
    onclick={handleBackdropClick}
  >
    <div
      class="dialog-card modal-surface modal-guide"
      data-testid="guide-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={messages.howToPlay.title}
    >
      <div class="modal-top modal-guide-top">
        <div class="guide-modal-title-group">
          <h3 class="modal-title">{messages.howToPlay.title}</h3>
          <span class="guide-step-counter">{slide + 1} / {total}</span>
        </div>
        <button
          class="btn-ghost modal-close-btn"
          data-testid="guide-close-btn"
          aria-label={messages.howToPlay.closeLabel}
          onclick={close}
        >
          ✕
        </button>
      </div>

      <div class="guide-carousel">
        <button
          class="guide-nav-btn"
          data-testid="guide-prev-btn"
          aria-label={messages.howToPlay.prevLabel}
          disabled={slide === 0}
          onclick={prev}
        >
          ‹
        </button>

        <div class="guide-stage">
          <div class="guide-slide">
            <div class="guide-caption">
              <span class="guide-kicker">{slides[slide].kicker}</span>
              <div class="guide-headline">{slides[slide].headline}</div>
            </div>
            <div class="guide-illustration">
              {#if slide === 0}
                <OverviewSvg />
              {:else if slide === 1}
                <FormationSvg />
              {:else if slide === 2}
                <HandlersSvg />
              {:else}
                <MatchSvg />
              {/if}
            </div>
          </div>
        </div>

        <button
          class="guide-nav-btn"
          data-testid="guide-next-btn"
          aria-label={messages.howToPlay.nextLabel}
          disabled={slide === total - 1}
          onclick={next}
        >
          ›
        </button>
      </div>

      <div class="dialog-footer clean-footer guide-footer">
        <div
          class="guide-dots"
          role="tablist"
          aria-label={messages.howToPlay.dotsLabel}
        >
          {#each dotIndexes as index (index)}
            <button
              class="guide-dot"
              class:active={index === slide}
              data-testid={`guide-dot-${index}`}
              aria-label={messages.howToPlay.frameLabel(index + 1)}
              onclick={() => (slide = index)}
            ></button>
          {/each}
        </div>
        <button
          class="btn-ide-primary"
          data-testid="guide-confirm-btn"
          onclick={close}
        >
          {messages.howToPlay.confirm}
        </button>
      </div>
    </div>
  </div>
{/if}
