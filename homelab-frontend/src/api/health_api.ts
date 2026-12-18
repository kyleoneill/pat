import axios from 'axios'
import type {
  Exercise,
  ExerciseInput,
  ExerciseGroup,
  ExerciseGroupInput,
  Workout,
  WorkoutInput
} from '@/models/health_interfaces'

// Exercise
export const createExercise = (data: ExerciseInput) =>
  axios.post<Exercise>('/health/exercise', data)

export const getAllExercises = () => axios.get<Exercise[]>('/health/exercise')

export const updateExercise = (id: string, data: Omit<ExerciseInput, 'slug'>) =>
  axios.put<Exercise>(`/health/exercise/${id}`, data)

export const deleteExercise = (id: string) => axios.delete(`/health/exercise/${id}`)

// ExerciseGroup
export const createExerciseGroup = (data: ExerciseGroupInput) =>
  axios.post<ExerciseGroup>('/health/exercise_group', data)

export const getAllExerciseGroups = () => axios.get<ExerciseGroup[]>('/health/exercise_group')

export const updateExerciseGroup = (id: string, data: Omit<ExerciseGroupInput, 'slug'>) =>
  axios.put<ExerciseGroup>(`/health/exercise_group/${id}`, data)

export const deleteExerciseGroup = (id: string) => axios.delete(`/health/exercise_group/${id}`)

// Workout
export const createWorkout = (data: WorkoutInput) => axios.post<Workout>('/health/workout', data)
export const getAllWorkouts = () => axios.get<Workout[]>('/health/workout')

export const updateWorkout = (id: string, data: WorkoutInput) =>
  axios.put<Workout>(`/health/workout/${id}`, data)

export const deleteWorkout = (id: string) => axios.delete(`/health/workout/${id}`)
