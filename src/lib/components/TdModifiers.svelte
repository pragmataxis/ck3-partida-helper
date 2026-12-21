<script lang="ts">
    import IconImg from "./IconImg.svelte";
    import type {
        ModifierGroup,
        ModifierSubgroup,
        ParameterModifiers,
        TradeNeedModifiers,
        TradeNeedRequirementsModifiers,
    } from "./modules/seeds/BuildingModifiers";
    import { buildingUtils } from "./utils/BuildingUtils";

    let { modifierGroup }: { modifierGroup?: ModifierGroup } = $props();
</script>

{@render buildGroupModifiers(modifierGroup)}

{#snippet buildGroupModifiers(group?: ModifierGroup)}
    {@const emptySubgroup = group?.subgroups.find((sg) => sg.subgroup === "")}
    <!-- Empty subgroup -->
    {#if emptySubgroup != null}
        <div class="subgroup">
            {@render buildSubgroupModifiers(emptySubgroup)}
        </div>
    {/if}
    {#each group?.subgroups.filter((sg) => sg.subgroup !== "") as subgroup}
        <hr />
        <div class="subgroup">
            <h2>{subgroup.subgroup}</h2>
            <div>
                {@render buildSubgroupModifiers(subgroup)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildSubgroupModifiers(subgroup?: ModifierSubgroup)}
    {@const emptyParaModifiers = subgroup?.parameterModifiers.find(
        (pm) => !pm.parameter_key,
    )}
    <!-- Empty paraModifier -->
    {#if emptyParaModifiers != null}
        <div class="paraModifiers">
            {@render buildParaModifiers(emptyParaModifiers)}
        </div>
    {/if}
    {#each subgroup?.parameterModifiers.filter((pm) => pm.parameter_key) as paraModifiers}
        <div class="paraModifiers">
            <h3>{buildingUtils.parseParameter(paraModifiers)}</h3>
            <div>
                {@render buildParaModifiers(paraModifiers)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildParaModifiers(paraModifiers?: ParameterModifiers)}
    {@const emptyTradeNeedModifiers = paraModifiers?.trade_need_modifiers.find(
        (tnm) => !tnm.trade_good,
    )}
    <!-- Empty tradeNeedModifiers -->
    {#if emptyTradeNeedModifiers != null}
        <div class="tradeNeedModifiers">
            {@render buildTradeNeedModifiers(emptyTradeNeedModifiers)}
        </div>
    {/if}
    {#each paraModifiers?.trade_need_modifiers.filter((tnm) => tnm.trade_good) as tradeNeedModifiers}
        <div class="tradeNeedModifiers">
            <h4>
                Trade good need met:
                {tradeNeedModifiers.trade_good_text}
                <IconImg
                    path={buildingUtils.getIconPath(
                        tradeNeedModifiers.trade_good ?? "",
                    )}
                    class="inline_icon"
                />
            </h4>
            <div>
                {@render buildTradeNeedModifiers(tradeNeedModifiers)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildTradeNeedModifiers(tnModifiers?: TradeNeedModifiers)}
    {@const emptyReqModifiers = tnModifiers?.requirement_modifiers.find(
        (rm) => !rm.trade_good_requirements_string,
    )}
    <!-- Empty requirementModifiers -->
    {#if emptyReqModifiers != null}
        <div class="reqModifiers">
            {@render buildModifier(emptyReqModifiers)}
        </div>
    {/if}
    {#each tnModifiers?.requirement_modifiers.filter((rm) => rm.trade_good_requirements_string) as reqModifiers}
        <div class="reqModifiers">
            <h5>
                Requirement(s): {reqModifiers.trade_good_requirements
                    .map((tgr) => tgr.parameter_text)
                    .join(", and ")}
            </h5>
            <div>
                {@render buildModifier(reqModifiers)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildModifier(reqModifiers?: TradeNeedRequirementsModifiers)}
    {#each reqModifiers?.modifiers as modifier}
        {@const symbol = buildingUtils.formatModifierSymbolPath(modifier)}
        <div class="modifier">
            {buildingUtils.formatModifierValue(modifier)}
            {#if symbol.length > 0}
                {#each symbol as s}
                    <IconImg path={s} class="inline_icon" alt={s} />
                {/each}
            {/if}
            {buildingUtils.formatModifierKey(modifier)}
        </div>
    {/each}
{/snippet}
