// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'lessons_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$LessonsState {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LessonsState);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LessonsState()';
}


}

/// @nodoc
class $LessonsStateCopyWith<$Res>  {
$LessonsStateCopyWith(LessonsState _, $Res Function(LessonsState) __);
}


/// Adds pattern-matching-related methods to [LessonsState].
extension LessonsStatePatterns on LessonsState {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( LessonsState_Idle value)?  idle,TResult Function( LessonsState_Loading value)?  loading,TResult Function( LessonsState_Loaded value)?  loaded,TResult Function( LessonsState_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case LessonsState_Idle() when idle != null:
return idle(_that);case LessonsState_Loading() when loading != null:
return loading(_that);case LessonsState_Loaded() when loaded != null:
return loaded(_that);case LessonsState_Failure() when failure != null:
return failure(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( LessonsState_Idle value)  idle,required TResult Function( LessonsState_Loading value)  loading,required TResult Function( LessonsState_Loaded value)  loaded,required TResult Function( LessonsState_Failure value)  failure,}){
final _that = this;
switch (_that) {
case LessonsState_Idle():
return idle(_that);case LessonsState_Loading():
return loading(_that);case LessonsState_Loaded():
return loaded(_that);case LessonsState_Failure():
return failure(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( LessonsState_Idle value)?  idle,TResult? Function( LessonsState_Loading value)?  loading,TResult? Function( LessonsState_Loaded value)?  loaded,TResult? Function( LessonsState_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case LessonsState_Idle() when idle != null:
return idle(_that);case LessonsState_Loading() when loading != null:
return loading(_that);case LessonsState_Loaded() when loaded != null:
return loaded(_that);case LessonsState_Failure() when failure != null:
return failure(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  idle,TResult Function()?  loading,TResult Function( List<LessonItemDto> msa,  List<LessonItemDto> method,  ProgressDto progress)?  loaded,TResult Function( ErrorReportDto report)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case LessonsState_Idle() when idle != null:
return idle();case LessonsState_Loading() when loading != null:
return loading();case LessonsState_Loaded() when loaded != null:
return loaded(_that.msa,_that.method,_that.progress);case LessonsState_Failure() when failure != null:
return failure(_that.report);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  idle,required TResult Function()  loading,required TResult Function( List<LessonItemDto> msa,  List<LessonItemDto> method,  ProgressDto progress)  loaded,required TResult Function( ErrorReportDto report)  failure,}) {final _that = this;
switch (_that) {
case LessonsState_Idle():
return idle();case LessonsState_Loading():
return loading();case LessonsState_Loaded():
return loaded(_that.msa,_that.method,_that.progress);case LessonsState_Failure():
return failure(_that.report);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  idle,TResult? Function()?  loading,TResult? Function( List<LessonItemDto> msa,  List<LessonItemDto> method,  ProgressDto progress)?  loaded,TResult? Function( ErrorReportDto report)?  failure,}) {final _that = this;
switch (_that) {
case LessonsState_Idle() when idle != null:
return idle();case LessonsState_Loading() when loading != null:
return loading();case LessonsState_Loaded() when loaded != null:
return loaded(_that.msa,_that.method,_that.progress);case LessonsState_Failure() when failure != null:
return failure(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class LessonsState_Idle extends LessonsState {
  const LessonsState_Idle(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LessonsState_Idle);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LessonsState.idle()';
}


}




/// @nodoc


class LessonsState_Loading extends LessonsState {
  const LessonsState_Loading(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LessonsState_Loading);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LessonsState.loading()';
}


}




/// @nodoc


class LessonsState_Loaded extends LessonsState {
  const LessonsState_Loaded({required  List<LessonItemDto> msa, required  List<LessonItemDto> method, required this.progress}): _msa = msa,_method = method,super._();
  

 final  List<LessonItemDto> _msa;
 List<LessonItemDto> get msa {
  if (_msa is EqualUnmodifiableListView) return _msa;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_msa);
}

 final  List<LessonItemDto> _method;
 List<LessonItemDto> get method {
  if (_method is EqualUnmodifiableListView) return _method;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_method);
}

 final  ProgressDto progress;

/// Create a copy of LessonsState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LessonsState_LoadedCopyWith<LessonsState_Loaded> get copyWith => _$LessonsState_LoadedCopyWithImpl<LessonsState_Loaded>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LessonsState_Loaded&&const DeepCollectionEquality().equals(other.msa, _msa)&&const DeepCollectionEquality().equals(other.method, _method)&&(identical(other.progress, progress) || other.progress == progress));
}


@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_msa),const DeepCollectionEquality().hash(_method),progress);
}

@override
String toString() {
    return 'LessonsState.loaded(msa: $msa, method: $method, progress: $progress)';
}


}

/// @nodoc
abstract mixin class $LessonsState_LoadedCopyWith<$Res> implements $LessonsStateCopyWith<$Res> {
  factory $LessonsState_LoadedCopyWith(LessonsState_Loaded value, $Res Function(LessonsState_Loaded) _then) = _$LessonsState_LoadedCopyWithImpl;
@useResult
$Res call({
 List<LessonItemDto> msa, List<LessonItemDto> method, ProgressDto progress
});


$ProgressDtoCopyWith<$Res> get progress;

}
/// @nodoc
class _$LessonsState_LoadedCopyWithImpl<$Res>
    implements $LessonsState_LoadedCopyWith<$Res> {
  _$LessonsState_LoadedCopyWithImpl(this._self, this._then);

  final LessonsState_Loaded _self;
  final $Res Function(LessonsState_Loaded) _then;

/// Create a copy of LessonsState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? msa = null,Object? method = null,Object? progress = null,}) {
  return _then(LessonsState_Loaded(
msa: null == msa ? _self._msa : msa // ignore: cast_nullable_to_non_nullable
as List<LessonItemDto>,method: null == method ? _self._method : method // ignore: cast_nullable_to_non_nullable
as List<LessonItemDto>,progress: null == progress ? _self.progress : progress // ignore: cast_nullable_to_non_nullable
as ProgressDto,
  ));
}

/// Create a copy of LessonsState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$ProgressDtoCopyWith<$Res> get progress {
  
  return $ProgressDtoCopyWith<$Res>(_self.progress, (value) {
    return _then(_self.copyWith(progress: value));
  });
}
}

/// @nodoc


class LessonsState_Failure extends LessonsState {
  const LessonsState_Failure({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of LessonsState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LessonsState_FailureCopyWith<LessonsState_Failure> get copyWith => _$LessonsState_FailureCopyWithImpl<LessonsState_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LessonsState_Failure&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'LessonsState.failure(report: $report)';
}


}

/// @nodoc
abstract mixin class $LessonsState_FailureCopyWith<$Res> implements $LessonsStateCopyWith<$Res> {
  factory $LessonsState_FailureCopyWith(LessonsState_Failure value, $Res Function(LessonsState_Failure) _then) = _$LessonsState_FailureCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$LessonsState_FailureCopyWithImpl<$Res>
    implements $LessonsState_FailureCopyWith<$Res> {
  _$LessonsState_FailureCopyWithImpl(this._self, this._then);

  final LessonsState_Failure _self;
  final $Res Function(LessonsState_Failure) _then;

/// Create a copy of LessonsState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(LessonsState_Failure(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

// dart format on
