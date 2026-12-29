<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import * as api from '@/api/health_api'
import ExerciseAmountEditor from '@/components/health/ExerciseAmountEditor.vue'
import ConfirmationModal from '@/components/shared/ConfirmationModal.vue'
import { useConfirmation } from '@/composables/useConfirmation'
import { bodyParts } from '@/models/health_interfaces'
import type {
  BodyPart,
  Exercise,
  ExerciseAmount,
  ExerciseGroup,
  Workout
} from '@/models/health_interfaces'
import useToasterStore from '@/stores/useToasterStore'

type Section = 'workouts' | 'groups' | 'exercises'
const toaster = useToasterStore()
const section = ref<Section>('workouts')
const exercises = ref<Exercise[]>([])
const groups = ref<ExerciseGroup[]>([])
const workouts = ref<Workout[]>([])
const loading = ref(true)
const loadFailed = ref(false)
const busy = ref(false)
const formOpen = ref(false)
const editingId = ref<string | null>(null)
const name = ref('')
const slug = ref('')
watch(name, (value) => {
  if (editingId.value) return
  slug.value = value
    .toLowerCase()
    .normalize('NFC')
    .replace(/[^\p{L}\p{N}\s]/gu, '')
    .trim()
    .replace(/\s+/g, '-')
})
const bodyPart = ref<BodyPart>('Chest')
const amounts = ref<ExerciseAmount[]>([])
const duration = ref<number | ''>('')
const durationRequired = ref(false)
const selectedGroup = ref('')
const formError = ref('')
const orderedWorkouts = computed(() =>
  [...workouts.value].sort((a, b) => b.date_time - a.date_time)
)
const sectionLabel = computed(
  () => ({ workouts: 'workout', groups: 'exercise group', exercises: 'exercise' })[section.value]
)
const itemType = computed(
  () =>
    ({
      workouts: 'Workout',
      groups: 'Exercise Group',
      exercises: 'Exercise'
    })[section.value]
)
const { confirmation, confirm, respond } = useConfirmation()

function recordLabel(id: string) {
  const records =
    section.value === 'exercises'
      ? exercises.value
      : section.value === 'groups'
        ? groups.value
        : workouts.value
  const record = records.find((record) => record._id === id)
  if (!record) return id
  return 'name' in record ? record.name : workoutDate(record.date_time)
}

async function load() {
  loading.value = true
  loadFailed.value = false
  try {
    const [exerciseResponse, groupResponse, workoutResponse] = await Promise.all([
      api.getAllExercises(),
      api.getAllExerciseGroups(),
      api.getAllWorkouts()
    ])
    exercises.value = exerciseResponse.data
    groups.value = groupResponse.data
    workouts.value = workoutResponse.data
  } catch (error) {
    loadFailed.value = true
    toaster.responseError({ error })
  } finally {
    loading.value = false
  }
}

function changeSection(value: Section) {
  section.value = value
  formOpen.value = false
}

function openForm(record?: Exercise | ExerciseGroup | Workout) {
  editingId.value = record?._id ?? null
  name.value = record && 'name' in record ? record.name : ''
  slug.value = record && 'slug' in record ? record.slug : ''
  bodyPart.value = record && 'body_part' in record ? record.body_part : 'Chest'
  amounts.value =
    record && 'exercises' in record ? record.exercises.map((amount) => ({ ...amount })) : []
  duration.value = record && 'workout_length' in record ? (record.workout_length ?? '') : ''
  durationRequired.value = duration.value !== ''
  selectedGroup.value = ''
  formError.value = ''
  formOpen.value = true
}

function applyGroup() {
  const group = groups.value.find((group) => group._id === selectedGroup.value)
  if (group) amounts.value = group.exercises.map((amount) => ({ ...amount }))
}

function validPositiveInteger(value: number | '') {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0
}

async function save() {
  if (busy.value) return
  formError.value = ''
  if (
    section.value !== 'workouts' &&
    (!name.value.trim() || (!editingId.value && !slug.value.trim()))
  ) {
    formError.value = 'Enter a name and slug.'
    return
  }
  if (
    section.value !== 'exercises' &&
    (!amounts.value.length ||
      amounts.value.some(
        (amount) =>
          !exercises.value.some((exercise) => exercise._id === amount.exercise_id) ||
          !validPositiveInteger(amount.sets) ||
          !validPositiveInteger(amount.reps)
      ))
  ) {
    formError.value =
      'Add at least one available exercise with positive whole numbers for sets and reps.'
    return
  }
  if (
    section.value === 'workouts' &&
    ((duration.value !== '' && !validPositiveInteger(duration.value)) ||
      (durationRequired.value && duration.value === ''))
  ) {
    formError.value =
      'Enter a positive whole number of minutes. An existing duration cannot be cleared.'
    return
  }

  const id = editingId.value
  if (
    id &&
    !(await confirm({ action: 'update', itemType: itemType.value, itemName: recordLabel(id) }))
  )
    return
  busy.value = true
  try {
    if (section.value === 'exercises') {
      const data = { name: name.value.trim(), body_part: bodyPart.value }
      const response = id
        ? await api.updateExercise(id, data)
        : await api.createExercise({ ...data, slug: slug.value.trim() })
      exercises.value = id
        ? exercises.value.map((exercise) => (exercise._id === id ? response.data : exercise))
        : [...exercises.value, response.data]
    } else if (section.value === 'groups') {
      const data = { name: name.value.trim(), exercises: amounts.value }
      const response = id
        ? await api.updateExerciseGroup(id, data)
        : await api.createExerciseGroup({ ...data, slug: slug.value.trim() })
      groups.value = id
        ? groups.value.map((group) => (group._id === id ? response.data : group))
        : [...groups.value, response.data]
    } else {
      const data = {
        exercises: amounts.value,
        ...(duration.value === '' ? {} : { workout_length: duration.value })
      }
      const response = id ? await api.updateWorkout(id, data) : await api.createWorkout(data)
      workouts.value = id
        ? workouts.value.map((workout) => (workout._id === id ? response.data : workout))
        : [...workouts.value, response.data]
    }
    formOpen.value = false
    toaster.success({ text: `${id ? 'Updated' : 'Created'} ${sectionLabel.value}.` })
  } catch (error) {
    toaster.responseError({ error })
    formError.value = 'Could not save. Your changes are still here; please try again.'
  } finally {
    busy.value = false
  }
}

function exerciseInUse(id: string) {
  return [...groups.value, ...workouts.value].some((record) =>
    record.exercises.some((amount) => amount.exercise_id === id)
  )
}

async function remove(id: string) {
  if (busy.value) return
  if (section.value === 'exercises' && exerciseInUse(id)) {
    toaster.warning({
      text: 'Remove this exercise from saved groups and workouts before deleting it.'
    })
    return
  }
  if (!(await confirm({ action: 'delete', itemType: itemType.value, itemName: recordLabel(id) })))
    return
  busy.value = true
  try {
    if (section.value === 'exercises') {
      await api.deleteExercise(id)
      exercises.value = exercises.value.filter((exercise) => exercise._id !== id)
    } else if (section.value === 'groups') {
      await api.deleteExerciseGroup(id)
      groups.value = groups.value.filter((group) => group._id !== id)
    } else {
      await api.deleteWorkout(id)
      workouts.value = workouts.value.filter((workout) => workout._id !== id)
    }
    toaster.success({ text: `Deleted ${sectionLabel.value}.` })
  } catch (error) {
    toaster.responseError({ error })
  } finally {
    busy.value = false
  }
}

function exerciseName(id: string) {
  return exercises.value.find((exercise) => exercise._id === id)?.name ?? 'Unavailable exercise'
}

function bodyPartLabel(value: string) {
  return value.replace(/([a-z])([A-Z])/g, '$1 $2')
}

function workoutDate(value: number) {
  return new Date(value * 1000).toLocaleString()
}

onMounted(load)
</script>

<template>
  <section class="health">
    <ConfirmationModal
      v-if="confirmation"
      v-bind="confirmation"
      @confirm="respond(true)"
      @cancel="respond(false)"
    />
    <h2>Health</h2>
    <div>
      <h3>Nutrition</h3>
      <p>todo</p>
    </div>
    <br />
    <div>
      <h3>Exercise and Workouts</h3>
      <nav class="sections" aria-label="Health sections">
        <button
          v-for="(label, key) in {
            workouts: 'Workouts',
            groups: 'Exercise groups',
            exercises: 'Exercises'
          }"
          :key="key"
          type="button"
          class="button"
          :aria-pressed="section === key"
          :disabled="busy"
          @click="changeSection(key)"
        >
          {{ label }}
        </button>
      </nav>

      <p v-if="loading" role="status">Loading health data…</p>
      <div v-else-if="loadFailed" role="alert">
        <p>Health data could not be loaded.</p>
        <button type="button" class="button" @click="load">Retry</button>
      </div>
      <template v-else>
        <button v-if="!formOpen" type="button" class="button" :disabled="busy" @click="openForm()">
          {{ section === 'workouts' ? 'Log workout' : `Create ${sectionLabel}` }}
        </button>

        <!-- Create/Edit form for workouts, exercises, exercise groups -->
        <form v-if="formOpen" class="editor" @submit.prevent="save">
          <h3>{{ editingId ? 'Edit' : 'New' }} {{ sectionLabel }}</h3>
          <fieldset :disabled="busy">
            <template v-if="section !== 'workouts'">
              <label for="health-name">Name</label>
              <input id="health-name" v-model="name" required />
              <template v-if="!editingId">
                <label for="health-slug">Slug</label>
                <input id="health-slug" v-model="slug" required aria-describedby="slug-help" />
                <p id="slug-help" class="hint">
                  Fills in as you type the name. You can edit it before saving.
                </p>
              </template>
            </template>

            <template v-if="section === 'exercises'">
              <label for="health-body-part">Body part</label>
              <select id="health-body-part" v-model="bodyPart">
                <option v-for="part in bodyParts" :key="part" :value="part">
                  {{ bodyPartLabel(part) }}
                </option>
              </select>
            </template>

            <template v-else>
              <template v-if="section === 'workouts'">
                <p v-if="!editingId" class="hint">This workout will be dated when you save it.</p>
                <label for="health-group">Fill from an exercise group</label>
                <div class="actions">
                  <select id="health-group" v-model="selectedGroup">
                    <option value="">Select a group</option>
                    <option v-for="group in groups" :key="group._id" :value="group._id">
                      {{ group.name }}
                    </option>
                  </select>
                  <button
                    type="button"
                    class="button"
                    :disabled="!selectedGroup"
                    @click="applyGroup"
                  >
                    Use group
                  </button>
                </div>
                <p class="hint">
                  Using a group replaces the exercises below. You can adjust them before saving.
                </p>
                <label for="health-duration"
                  >Duration in minutes{{ durationRequired ? '' : ' (optional)' }}</label
                >
                <input
                  id="health-duration"
                  v-model.number="duration"
                  type="number"
                  min="1"
                  step="1"
                  :required="durationRequired"
                />
                <p v-if="editingId && durationRequired" class="hint">
                  An existing duration can be changed but cannot be cleared.
                </p>
              </template>
              <ExerciseAmountEditor v-model="amounts" :exercises="exercises" :disabled="busy" />
            </template>
            <p v-if="formError" role="alert" class="error-text">{{ formError }}</p>
            <div class="actions">
              <button type="submit" class="button">{{ busy ? 'Saving…' : 'Save' }}</button>
              <button type="button" class="button" @click="formOpen = false">Cancel</button>
            </div>
          </fieldset>
        </form>

        <!-- Exercise section -->
        <template v-else-if="section === 'exercises'">
          <p v-if="!exercises.length" class="empty">
            No exercises yet. Create your first exercise to start building workouts.
          </p>
          <article v-for="exercise in exercises" :key="exercise._id" class="record">
            <h3>{{ exercise.name }}</h3>
            <p>{{ bodyPartLabel(exercise.body_part) }} · {{ exercise.slug }}</p>
            <div class="actions">
              <button type="button" class="button" :disabled="busy" @click="openForm(exercise)">
                Edit
              </button>
              <button
                type="button"
                class="button delete-button"
                :disabled="busy || exerciseInUse(exercise._id)"
                @click="remove(exercise._id)"
              >
                Delete
              </button>
            </div>
            <p v-if="exerciseInUse(exercise._id)" class="hint">
              Used in a group or workout, remove those references before deleting.
            </p>
          </article>
        </template>

        <!-- Exercise group section -->
        <template v-else-if="section === 'groups'">
          <p v-if="!groups.length" class="empty">
            No exercise groups yet. Save a routine to reuse it in your workouts.
          </p>
          <article v-for="group in groups" :key="group._id" class="record">
            <h3>{{ group.name }}</h3>
            <p class="hint">{{ group.slug }}</p>
            <ul>
              <li v-for="(amount, index) in group.exercises" :key="index">
                {{ exerciseName(amount.exercise_id) }} — {{ amount.sets }} sets ×
                {{ amount.reps }} reps
              </li>
            </ul>
            <div class="actions">
              <button type="button" class="button" :disabled="busy" @click="openForm(group)">
                Edit
              </button>
              <button type="button" class="button delete-button" :disabled="busy" @click="remove(group._id)">
                Delete
              </button>
            </div>
          </article>
        </template>

        <!-- Workout section -->
        <template v-else>
          <p v-if="!workouts.length" class="empty">
            No workouts logged yet. Add exercises, then log your first workout.
          </p>
          <article v-for="workout in orderedWorkouts" :key="workout._id" class="record">
            <h3>{{ workoutDate(workout.date_time) }}</h3>
            <p v-if="workout.workout_length != null">{{ workout.workout_length }} minutes</p>
            <ul>
              <li v-for="(amount, index) in workout.exercises" :key="index">
                {{ exerciseName(amount.exercise_id) }} — {{ amount.sets }} sets ×
                {{ amount.reps }} reps
              </li>
            </ul>
            <div class="actions">
              <button type="button" class="button" :disabled="busy" @click="openForm(workout)">
                Edit
              </button>
              <button type="button" class="button delete-button" :disabled="busy" @click="remove(workout._id)">
                Delete
              </button>
            </div>
          </article>
        </template>
      </template>
    </div>
  </section>
</template>

<style scoped>
.health {
  max-width: 55rem;
}

.sections,
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-block: 1rem;
}

input,
select {
  font: inherit;
  padding: 0.35rem 0.6rem;
}

.editor,
.record {
  padding: 1rem;
  border: 1px solid var(--color-border);
  border-radius: 5px;
  margin-top: 1rem;
  max-width: 35rem;
}

.editor {
  background: var(--color-background-soft);
}

.editor > fieldset {
  border: 0;
  padding: 0;
  min-width: 0;
}

label {
  display: block;
  margin-top: 0.75rem;
}

input,
select {
  max-width: 100%;
  margin-bottom: 0.5rem;
}

.hint {
  color: var(--dark-color-text);
  font-size: var(--small-text-size);
}

.empty {
  margin-top: 1rem;
}
</style>
