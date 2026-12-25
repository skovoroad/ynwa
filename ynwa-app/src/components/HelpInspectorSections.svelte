<script lang="ts">
  import { messages } from '../i18n';
  import { parseInlineSegments } from '../i18n/docs/inlineText';
  import type { HelpSectionId } from '../i18n/docs/types';

  interface Props {
    openIds?: readonly HelpSectionId[];
    onToggle?: (id: HelpSectionId) => void;
  }

  let { openIds, onToggle }: Props = $props();

  let uncontrolledOpenIds = $state<HelpSectionId[]>([]);
  let effectiveOpenIds = $derived(openIds ?? uncontrolledOpenIds);

  function isOpen(id: HelpSectionId): boolean {
    return effectiveOpenIds.includes(id);
  }

  function toggle(id: HelpSectionId) {
    if (onToggle) {
      onToggle(id);
      return;
    }
    uncontrolledOpenIds = effectiveOpenIds.includes(id)
      ? effectiveOpenIds.filter((existing) => existing !== id)
      : [...effectiveOpenIds, id];
  }
</script>

{#snippet inlineText(text: string)}{#each parseInlineSegments(text) as segment}{#if segment.kind === 'code'}<code class="inspector-help-inline-code">{segment.text}</code>{:else if segment.kind === 'strong'}<strong>{segment.text}</strong>{:else}{segment.text}{/if}{/each}{/snippet}

{#each messages.editor.help as doc (doc.id)}
  {@const open = isOpen(doc.id)}
  <section
    class={`inspector-sec inspector-sec-help${open ? ' open' : ''}`}
    data-testid={`inspector-help-section-${doc.id}`}
  >
    <button
      type="button"
      class="inspector-sec-header"
      data-testid={`inspector-help-header-${doc.id}`}
      aria-expanded={open}
      onclick={() => toggle(doc.id)}
    >
      <span class="inspector-sec-head-left">
        <span class="inspector-chevron" aria-hidden="true">▾</span>
        <span
          class="inspector-sec-title"
          data-testid={`inspector-help-title-${doc.id}`}
        >
          {doc.title}
        </span>
      </span>
    </button>
    {#if open}
      <div
        class="inspector-help-body"
        data-testid={`inspector-help-body-${doc.id}`}
      >
        {#if doc.intro}
          <p class="inspector-help-intro">
            {@render inlineText(doc.intro)}
          </p>
        {/if}
        {#each doc.groups as group, groupIndex (groupIndex)}
          <div class="inspector-help-group" data-testid="inspector-help-group">
            <div
              class="inspector-help-group-title"
              data-testid="inspector-help-group-title"
            >
              {group.title}
            </div>
            {#if group.intro}
              <p class="inspector-help-paragraph">
                {@render inlineText(group.intro)}
              </p>
            {/if}
            {#each group.blocks as block, blockIndex (blockIndex)}
              {#if block.kind === 'heading'}
                <h3
                  class="inspector-help-heading"
                  data-testid="inspector-help-heading"
                >
                  {@render inlineText(block.text)}
                </h3>
              {:else if block.kind === 'paragraph'}
                <p
                  class="inspector-help-paragraph"
                  data-testid="inspector-help-paragraph"
                >
                  {@render inlineText(block.text)}
                </p>
              {:else if block.kind === 'bullets'}
                <ul
                  class="inspector-help-bullets"
                  data-testid="inspector-help-bullets"
                >
                  {#each block.items as item, itemIndex (itemIndex)}
                    <li>{@render inlineText(item)}</li>
                  {/each}
                </ul>
              {:else if block.kind === 'entries'}
                <div class="inspector-help-entries">
                  {#each block.items as item, itemIndex (itemIndex)}
                    <div
                      class="inspector-help-entry"
                      data-testid="inspector-help-entry"
                    >
                      <code
                        class="inspector-help-entry-signature"
                        data-testid="inspector-help-entry-signature"
                      >
                        {item.signature}
                      </code>
                      {#if item.meta !== undefined}
                        <span
                          class="inspector-help-entry-meta"
                          data-testid="inspector-help-entry-meta"
                        >
                          {@render inlineText(item.meta)}
                        </span>
                      {/if}
                      <p
                        class="inspector-help-entry-description"
                        data-testid="inspector-help-entry-description"
                      >
                        {@render inlineText(item.description)}
                      </p>
                    </div>
                  {/each}
                </div>
              {:else if block.kind === 'code'}
                <pre
                  class="inspector-help-code"
                  data-testid="inspector-help-code"
                ><code>{block.code}</code></pre>
              {/if}
            {/each}
          </div>
        {/each}
      </div>
    {/if}
  </section>
{/each}
