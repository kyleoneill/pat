<script setup lang="ts">
import type { Exercise, ExerciseAmount } from '@/models/health_interfaces'

const props = defineProps<{
  modelValue: ExerciseAmount[]
  exercises: Exercise[]
  disabled?: boolean
}>()
const emit = defineEmits<{ 'update:modelValue': [value: ExerciseAmount[]] }>()

function update(index: number, field: keyof ExerciseAmount, value: string) {
  emit(
    'update:modelValue',
    props.modelValue.map((amount, i) =>
      i === index ? { ...amount, [field]: field === 'exercise_id' ? value : Number(value) } : amount
    )
  )
}

function add() {
  emit('update:modelValue', [
    ...props.modelValue,
    { exercise_id: props.exercises[0]._id, sets: 3, reps: 10 }
  ])
}
</script>

<template>
  <fieldset :disabled="disabled">
    <legend>Exercises</legend>
    <p v-if="!exercises.length">Create an exercise in the Exercises section to get started.</p>
    <div v-for="(amount, index) in modelValue" :key="index" class="amount-row">
      <label>
        Exercise
        <select
          :value="amount.exercise_id"
          required
          @change="update(index, 'exercise_id', ($event.target as HTMLSelectElement).value)"
        >
          <option
            v-if="!exercises.some((exercise) => exercise._id === amount.exercise_id)"
            :value="amount.exercise_id"
            disabled
          >
            Unavailable exercise — select a replacement
          </option>
          <option v-for="exercise in exercises" :key="exercise._id" :value="exercise._id">
            {{ exercise.name }}
          </option>
        </select>
      </label>
      <label>
        Sets
        <input
          type="number"
          min="1"
          step="1"
          required
          :value="amount.sets"
          @input="update(index, 'sets', ($event.target as HTMLInputElement).value)"
        />
      </label>
      <label>
        Reps
        <input
          type="number"
          min="1"
          step="1"
          required
          :value="amount.reps"
          @input="update(index, 'reps', ($event.target as HTMLInputElement).value)"
        />
      </label>
      <button
        type="button"
        class="button"
        :aria-label="`Remove exercise ${index + 1}`"
        @click="
          emit(
            'update:modelValue',
            modelValue.filter((_, i) => i !== index)
          )
        "
      >
        Remove
      </button>
    </div>
    <button class="button" type="button" :disabled="!exercises.length" @click="add">Add exercise</button>
  </fieldset>
</template>

<style scoped>
fieldset {
  border: 1px solid var(--color-border);
  padding: 1rem;
}
.amount-row {
  display: flex;
  align-items: end;
  flex-wrap: wrap;
  gap: 0.75rem;
  margin-bottom: 1rem;
}
label {
  display: grid;
  gap: 0.25rem;
}
select {
  max-width: 100%;
}
input {
  width: 5rem;
}
button,
input,
select {
  font: inherit;
  padding: 0.3rem;
}
</style>
