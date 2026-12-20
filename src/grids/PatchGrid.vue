<script setup>
import {onMounted, onUpdated, ref} from "vue";
import {invoke} from '@tauri-apps/api/core';

  const props = defineProps(['tabs', 'sections', 'type']);
  let activeTabIdx = ref(0);

  let tabStartIds = ref([1]);
  let sectionStartIds = ref([1]);
  let sectionsActive = ref([])
  let rowLabelWidth = ref(100);

  let patchModel = ref([]);

  onMounted(() => {
    for (let i = 1; i < props.tabs.length; i++) {
      tabStartIds.value.push(tabStartIds.value[i - 1] + props.tabs[i - 1].len);
    }

    for (let i = 1; i < props.sections.length; i++) {
      sectionStartIds.value.push(sectionStartIds.value[i - 1] + props.sections[i - 1].len);
    }

    for (let i = 0; i < props.sections.length; i++) {
      sectionsActive.value.push(1);
    }

    for (let i = 0; i < props.tabs.length; i++) {
      console.log("Initializing for tab")
      for (let j = 0; j < props.tabs[i].len; j++) {
        patchModel.value.push(0);
        console.log("Initialized row")
      }
    }

    updateStickyPos()
  })

  function switchActive(idx) {
    activeTabIdx.value = idx;
  }

  const corner = ref();

  onUpdated(() => {
    updateStickyPos()
  })

  // Set the top corner of the grid to hide up to the width of the row labels
  // When vertical tabs are switched
  function updateStickyPos() {
    rowLabelWidth.value = corner.value.clientWidth;
  }

  // Switch a grid section between active and inactive
  function toggleSection(idx) {
    if (sectionsActive.value[idx] === 1) {
      sectionsActive.value[idx] = 0;
    } else {
      sectionsActive.value[idx] = 1;
    }
  }

  // Define refs for selections and patching
  let blockMode = ref(false);
  let hoverCol = ref(0)
  let selectedAnchor = ref([]);

  function toggleSelected(i, j) {
    if (blockMode.value) {
      let [currI, currJ] = selectedAnchor.value;
      console.log(selectedAnchor.value)
      if (currI == i && currJ == j) {
        selectedAnchor.value = []
        blockMode.value = false;
        return;
      }
    }

    selectedAnchor.value = [i, j];
    blockMode.value = true;
  }

  async function handleUIPatchChange(i, j) {
    // Take a backup of previous patch settings in case invocation of Rust returns an error
    let prev = patchModel.value;

    if (blockMode.value) {
      let colStart = selectedAnchor.value[1];
      for (let col = selectedAnchor.value[1]; col < hoverCol.value; col++) {
        let rowStart = selectedAnchor.value[0] - 1;
        patchModel.value[rowStart + (col - colStart)] = col;
        console.log("Set:" + rowStart + col - colStart + " To: " + col);
      }
      blockMode.value = false;
      selectedAnchor.value = [];
    } else if (patchModel.value[i-1] !== j) {
      patchModel.value[i-1] = j;
    } else {
      patchModel.value[i-1] = 0;
    }
    invoke('change_patch', {patchType: props.type, data: patchModel.value}).catch((err) => {
      // TODO: Design better error dialog at some point
      // Reset change and display error if invocation fails
      patchModel.value = prev;
      window.alert(err);
    });
  }

</script>

<template>
  <div class="grid-wrapper">
    <div class="grid-tabs">
      <div
          v-for="(tab, idx) in props.tabs"
          :class="{
            'grid-tab': true,
            active: (idx === activeTabIdx)}"
          @click="switchActive(idx)"
      >{{ tab.name }} 1-{{ tab.len }}</div>
    </div>
    <div class="grid-content">
      <div class="row-labels">
        <div class="corner-fill" ref="corner"></div>
        <div
            class="row-label"
            v-for="i in props.tabs[activeTabIdx].len"
        >{{ props.tabs[activeTabIdx].name }} {{ i }}</div>
      </div>
      <div
          v-for="(section, idx) in props.sections"
          class="grid-section"
      >
        <div class="section-back">
          <div
              :class="{
                  'section-header': true,
                  'first': (idx === 0),
                  'open': (sectionsActive[idx] === 1)}"
              :style="{ 'position': 'sticky', 'left': rowLabelWidth + 'px'}"
              @click="toggleSection(idx)"
          >{{ section.name }}</div>
          <div v-if="sectionsActive[idx] === 1" class="section-nums">
            <div
                v-for="i in section.len"
                :class="{'last': (i === section.len)}"
            >{{ i }}</div>
          </div>
          <div v-else class="closed-section-label">
            1 - {{ section.len }}
          </div>
        </div>
        <div class="patch-section">
          <table class="patch-table">
            <tbody>
              <tr
                v-for="i in props.tabs[activeTabIdx].len"
              >
                <td
                    v-if="sectionsActive[idx] === 1"
                    v-for="j in section.len"
                >
                  <div
                      :class="{
                        'patch-highlight': true,
                        'line-cell': (
                            blockMode &&
                            (j+sectionStartIds[idx] > selectedAnchor[1]) &&
                            (i + tabStartIds[activeTabIdx] - 1 > selectedAnchor[0]) &&
                            (j+sectionStartIds[idx] <= hoverCol) &&
                            ((i + tabStartIds[activeTabIdx] - 1-selectedAnchor[0]) === (j+sectionStartIds[idx]-selectedAnchor[1] - 1))
                            ),
                        'selected-cell': (selectedAnchor[0] === i + tabStartIds[activeTabIdx] - 1 && selectedAnchor[1] === j + sectionStartIds[idx] - 1),
                        'patched': (patchModel[i + tabStartIds[activeTabIdx] - 1-1] === j + sectionStartIds[idx] - 1 && !(selectedAnchor[0] === i + tabStartIds[activeTabIdx] - 1 && selectedAnchor[1] === j + sectionStartIds[idx] - 1))}"
                      @click.right="toggleSelected(i + tabStartIds[activeTabIdx] - 1, j + sectionStartIds[idx] - 1)"
                      @click.left="handleUIPatchChange(i + tabStartIds[activeTabIdx] - 1, j + sectionStartIds[idx] - 1)"
                      @mouseover="hoverCol = j + sectionStartIds[idx]"
                  ></div>
                </td>
                <td
                    v-else
                    :class="{closed: true, patched: (patchModel[i + tabStartIds[activeTabIdx] - 2] >= sectionStartIds[idx] && patchModel[i + tabStartIds[activeTabIdx] - 2] < sectionStartIds[idx] + section.len)}"
                >...</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
  @use "../styles/colors";

  div.grid-wrapper {
    min-height: fit-content;
  }

  div.grid-tabs {
    display: flex;
    flex-direction: row-reverse;
    padding-bottom: 40px;
    writing-mode: vertical-lr;
    transform: rotate(180deg);
    min-height: fit-content;
  }

  div.grid-tab {
    background-color: colors.$background-mid;
    border-radius: 4px;
    margin-top: 12px;
    margin-left: 12px;
    padding: 12px 3px 12px 3px;
    transition: background-color 0.2s;
    border: 1px solid black;
    text-wrap: nowrap;

    &:hover {
      cursor: pointer;
      background-color: colors.$tab-bg-hover;
    }

    &.active {
      background-color: colors.$primary;

      &:hover {
        background-color: colors.$primary-hover;
      }
    }
  }

  div.grid-wrapper {
    display: flex;
    flex-direction: row;
    width: 100%;
    height: 100%;
  }

  div.grid-content {
    background-color: colors.$background-dark;
    display: flex;
    flex-direction: row;
    width: 100%;
    height: 100%;
    border: 2px solid colors.$outline;
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: colors.$outline #2f2f2f00;
    padding: 0;
  }

  div.row-labels {
    z-index: 5;
    position: sticky;
    left: 0;
    height: fit-content;
  }

  div.corner-fill {
    width: 100%;
    height: 63px;
    border-bottom: 2px solid colors.$background-light;
    background-color: colors.$background-dark;
    position: sticky;
    top: 0;
  }

  div.row-label {
    text-wrap: nowrap;
    height: 1.85rem;
    background-color: colors.$background-light;
    padding-left: 0.8rem;
    padding-right: 0.8rem;
    font-size: 10pt;
    border-bottom: 0.1rem solid colors.$background-mid;
    border-top: 0.1rem solid colors.$background-light;
    text-align: right;
  }

  div.grid-section {
    margin-right: 4px;
    height: fit-content;
  }

  div.section-back {
    width: 100%;
    position: sticky;
    background-color: colors.$background-dark;
    top: 0;
    padding-top: 3px;
  }

  div.section-header {
    background-color: #232323;
    color: #606060;
    padding: 4px 12px 4px 12px;
    margin-right: auto;
    text-wrap: nowrap;
    max-width: fit-content;
    height: 1.8rem;
    border-radius: 5px 5px 0 0;
    transition: filter 0.2s;

    &.open {
      background-color: #404040;
      color: colors.$text;
    }

    &:hover {
      filter: brightness(130%);
      cursor: pointer;
    }

    &.first {
      border-left: none;
    }
  }

  div.section-nums {
    display: flex;
    flex-direction: row;

    div {
      flex: 1;
      height: 1.85rem;
      min-width: 1.85rem;
      text-align: center;
      vertical-align: middle;
      background-color: colors.$background-light;
      border-left: 2px solid colors.$background-light;
      z-index: 2;
      font-size: 10pt;
      color: colors.$outline;
      padding-top: 3px;

      &.last {
        min-width: 32px;
        border-right: 2px solid colors.$background-light;
      }
    }
  }

  div.closed-section-label {
    height: 1.8rem;
    text-align: center;
    vertical-align: middle;
    background-color: #1c1c1c;
    color: #606060;
    z-index: 2;
    font-size: 10pt;
    padding: 3px 12px 0 12px;
    width: 100%;
  }

  div.patch-section {
    table {
      border-right: 0.1rem solid colors.$background-light;
      background-color: colors.$background-mid;
      border-collapse: collapse;
      border-spacing: 0;
      width: 100%;

      tr {
        height: 1.85rem;
        border-bottom: 0.1rem solid colors.$background-light;
      }

      td {
          width: 1.85rem;
          height: 1.85rem;
          border-left: 0.1rem solid colors.$background-light;
          text-align: center;
          font-size: 10pt;
          color: colors.$outline;
          padding: 0;

          &:hover {
            cursor: pointer;
          }

          &.closed {
            width: 100%;
            min-width: 0;
            font-size: 15pt;
            background-color: colors.$background-dark;
            border: 0.1rem solid colors.$background-mid;
            cursor: auto;

            &.patched {
              background-color: colors.$primary-darkened
            }
          }
      }
    }
  }

  div.patch-highlight {
    background: none;
    height: 100%;
    width: 100%;

    &:hover {
      background-color: colors.$background-dark-1;
    }

    &.selected-cell {
      background-color: colors.$contrast-primary;
    }

    &.line-cell {
      background-color: colors.$highlight;
    }

    &.patched {
      background-color: colors.$primary;

      &:hover {
        background-color: colors.$primary-highlight;
      }
    }
  }
</style>