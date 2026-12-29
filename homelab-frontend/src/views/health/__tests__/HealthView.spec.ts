import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia } from 'pinia'
import HealthView from '../HealthView.vue'
import * as api from '@/api/health_api'
import { stubDialogs } from '@/components/shared/__tests__/dialog_helpers'

vi.mock('@/api/health_api', () => ({
  getAllExercises: vi.fn(),
  getAllExerciseGroups: vi.fn(),
  getAllWorkouts: vi.fn(),
  createExercise: vi.fn(),
  updateExercise: vi.fn(),
  deleteExercise: vi.fn(),
  createExerciseGroup: vi.fn(),
  updateExerciseGroup: vi.fn(),
  deleteExerciseGroup: vi.fn(),
  createWorkout: vi.fn(),
  updateWorkout: vi.fn(),
  deleteWorkout: vi.fn()
}))

const exercise = {
  _id: 'exercise-1',
  user_id: 'user-1',
  slug: 'bench-press',
  name: 'Bench press',
  body_part: 'Chest' as const
}
const group = {
  _id: 'group-1',
  user_id: 'user-1',
  slug: 'push-day',
  name: 'Push day',
  exercises: [{ exercise_id: exercise._id, sets: 3, reps: 10 }]
}
const workout = {
  _id: 'workout-1',
  user_id: 'user-1',
  date_time: 1700000000,
  exercises: group.exercises,
  workout_length: 30
}
let wrapper: VueWrapper
let restoreDialogs: () => void

async function start() {
  wrapper = mount(HealthView, { global: { plugins: [createPinia()] } })
  await flushPromises()
}

async function click(text: string) {
  const button = wrapper.findAll('button').find((button) => button.text() === text)
  if (!button) throw new Error(`Button not found: ${text}`)
  await button.trigger('click')
  await flushPromises()
}

beforeEach(() => {
  restoreDialogs = stubDialogs()
  vi.resetAllMocks()
  vi.mocked(api.getAllExercises).mockResolvedValue({ data: [exercise] } as Awaited<
    ReturnType<typeof api.getAllExercises>
  >)
  vi.mocked(api.getAllExerciseGroups).mockResolvedValue({ data: [group] } as Awaited<
    ReturnType<typeof api.getAllExerciseGroups>
  >)
  vi.mocked(api.getAllWorkouts).mockResolvedValue({ data: [workout] } as Awaited<
    ReturnType<typeof api.getAllWorkouts>
  >)
})

afterEach(() => {
  wrapper?.unmount()
  restoreDialogs()
  vi.restoreAllMocks()
})

describe('Health workflows', () => {
  it('retries failed initial loading without presenting missing data as an empty log', async () => {
    vi.mocked(api.getAllWorkouts).mockRejectedValueOnce(new Error('Offline'))
    await start()
    expect(wrapper.text()).toContain('Health data could not be loaded.')
    expect(wrapper.text()).not.toContain('No workouts logged yet.')
    await click('Retry')
    expect(wrapper.text()).toContain('Bench press — 3 sets × 10 reps')
  })

  it('creates an exercise with a slug generated from its name and the selected body part', async () => {
    vi.mocked(api.createExercise).mockResolvedValue({
      data: {
        ...exercise,
        _id: 'exercise-2',
        name: 'Cable  Row #2!',
        slug: 'cable-row-2',
        body_part: 'UpperBack'
      }
    } as Awaited<ReturnType<typeof api.createExercise>>)
    await start()
    await click('Exercises')
    await click('Create exercise')
    await wrapper.get('#health-name').setValue('Cable')
    expect(wrapper.get<HTMLInputElement>('#health-slug').element.value).toBe('cable')
    await wrapper.get('#health-name').setValue(' Cable  Row #2! ')
    expect(wrapper.get<HTMLInputElement>('#health-slug').element.value).toBe('cable-row-2')
    await wrapper.get('#health-body-part').setValue('UpperBack')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(api.createExercise).toHaveBeenCalledWith({
      name: 'Cable  Row #2!',
      slug: 'cable-row-2',
      body_part: 'UpperBack'
    })
    expect(wrapper.text()).toContain('Row')
    expect(wrapper.find('form').exists()).toBe(false)
  })

  it('updates a saved group without sending its immutable slug', async () => {
    vi.mocked(api.updateExerciseGroup).mockResolvedValue({
      data: { ...group, name: 'Push routine' }
    } as Awaited<ReturnType<typeof api.updateExerciseGroup>>)
    await start()
    await click('Exercise groups')
    await click('Edit')
    await wrapper.get('#health-name').setValue('Push routine')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(api.updateExerciseGroup).not.toHaveBeenCalled()
    expect(wrapper.get('dialog').text()).toContain(
      "Are you sure you want to update Exercise Group 'Push day'?"
    )
    await wrapper.get('dialog form').trigger('submit')
    await flushPromises()
    expect(api.updateExerciseGroup).toHaveBeenCalledWith(group._id, {
      name: 'Push routine',
      exercises: group.exercises
    })
    expect(wrapper.text()).toContain('Push routine')
  })

  it('copies a group into a workout and lets changes remain independent of the saved group', async () => {
    vi.mocked(api.createWorkout).mockResolvedValue({
      data: { ...workout, _id: 'workout-2' }
    } as Awaited<ReturnType<typeof api.createWorkout>>)
    await start()
    await click('Log workout')
    await wrapper.get('#health-group').setValue(group._id)
    await click('Use group')
    await wrapper.get('.amount-row input').setValue('4')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(api.createWorkout).toHaveBeenCalledWith({
      exercises: [{ exercise_id: exercise._id, sets: 4, reps: 10 }]
    })
    await click('Exercise groups')
    expect(wrapper.text()).toContain('3 sets × 10 reps')
  })

  it('rejects empty workouts and invalid sets without sending a request', async () => {
    await start()
    await click('Log workout')
    await wrapper.get('form').trigger('submit')
    expect(wrapper.get('[role="alert"]').text()).toContain('Add at least one available exercise')
    await click('Add exercise')
    await wrapper.get('.amount-row input').setValue('1.5')
    await wrapper.get('form').trigger('submit')
    expect(api.createWorkout).not.toHaveBeenCalled()
  })

  it('preserves the form after a failed save so it can be retried', async () => {
    vi.mocked(api.updateWorkout).mockRejectedValueOnce(new Error('Offline'))
    vi.mocked(api.updateWorkout).mockResolvedValueOnce({ data: workout } as Awaited<
      ReturnType<typeof api.updateWorkout>
    >)
    await start()
    await click('Edit')
    await wrapper.get('#health-duration').setValue('45')
    await wrapper.get('form').trigger('submit')
    expect(api.updateWorkout).not.toHaveBeenCalled()
    await wrapper.get('dialog form').trigger('submit')
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toContain('Your changes are still here')
    expect((wrapper.get('#health-duration').element as HTMLInputElement).value).toBe('45')
    await wrapper.get('form').trigger('submit')
    await wrapper.get('dialog form').trigger('submit')
    await flushPromises()
    expect(api.updateWorkout).toHaveBeenLastCalledWith(workout._id, {
      exercises: group.exercises,
      workout_length: 45
    })
    expect(wrapper.find('form').exists()).toBe(false)
  })

  it('prevents clearing a duration that the update endpoint cannot remove', async () => {
    await start()
    await click('Edit')
    await wrapper.get('#health-duration').setValue('')
    await wrapper.get('form').trigger('submit')
    expect(api.updateWorkout).not.toHaveBeenCalled()
    expect(wrapper.get('[role="alert"]').text()).toContain('cannot be cleared')
  })

  it('blocks deleting exercises referenced in groups or workouts', async () => {
    await start()
    await click('Exercises')
    const button = wrapper.findAll('button').find((button) => button.text() === 'Delete')!
    expect(button.attributes('disabled')).toBeDefined()
    expect(api.deleteExercise).not.toHaveBeenCalled()
  })

  it('deletes a workout only after confirmation and removes it from the log', async () => {
    vi.mocked(api.deleteWorkout).mockResolvedValue(
      {} as Awaited<ReturnType<typeof api.deleteWorkout>>
    )
    await start()
    await click('Delete')
    expect(api.deleteWorkout).not.toHaveBeenCalled()
    expect(wrapper.get('dialog').text()).toContain('Are you sure you want to delete Workout')
    await click('Cancel')
    expect(api.deleteWorkout).not.toHaveBeenCalled()
    await click('Delete')
    await wrapper.get('dialog form').trigger('submit')
    await flushPromises()
    expect(api.deleteWorkout).toHaveBeenCalledWith(workout._id)
    expect(wrapper.text()).toContain('No workouts logged yet.')
  })
})
