// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'progress.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$ProgressDto {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is ProgressDto);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'ProgressDto()';
}


}

/// @nodoc
class $ProgressDtoCopyWith<$Res>  {
$ProgressDtoCopyWith(ProgressDto _, $Res Function(ProgressDto) __);
}


/// Adds pattern-matching-related methods to [ProgressDto].
extension ProgressDtoPatterns on ProgressDto {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( ProgressDto_Assessed value)?  assessed,TResult Function( ProgressDto_NoInstrumentAssigned value)?  noInstrumentAssigned,TResult Function( ProgressDto_UnknownLevel value)?  unknownLevel,TResult Function( ProgressDto_NotAMusician value)?  notAMusician,TResult Function( ProgressDto_Unavailable value)?  unavailable,required TResult orElse(),}){
final _that = this;
switch (_that) {
case ProgressDto_Assessed() when assessed != null:
return assessed(_that);case ProgressDto_NoInstrumentAssigned() when noInstrumentAssigned != null:
return noInstrumentAssigned(_that);case ProgressDto_UnknownLevel() when unknownLevel != null:
return unknownLevel(_that);case ProgressDto_NotAMusician() when notAMusician != null:
return notAMusician(_that);case ProgressDto_Unavailable() when unavailable != null:
return unavailable(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( ProgressDto_Assessed value)  assessed,required TResult Function( ProgressDto_NoInstrumentAssigned value)  noInstrumentAssigned,required TResult Function( ProgressDto_UnknownLevel value)  unknownLevel,required TResult Function( ProgressDto_NotAMusician value)  notAMusician,required TResult Function( ProgressDto_Unavailable value)  unavailable,}){
final _that = this;
switch (_that) {
case ProgressDto_Assessed():
return assessed(_that);case ProgressDto_NoInstrumentAssigned():
return noInstrumentAssigned(_that);case ProgressDto_UnknownLevel():
return unknownLevel(_that);case ProgressDto_NotAMusician():
return notAMusician(_that);case ProgressDto_Unavailable():
return unavailable(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( ProgressDto_Assessed value)?  assessed,TResult? Function( ProgressDto_NoInstrumentAssigned value)?  noInstrumentAssigned,TResult? Function( ProgressDto_UnknownLevel value)?  unknownLevel,TResult? Function( ProgressDto_NotAMusician value)?  notAMusician,TResult? Function( ProgressDto_Unavailable value)?  unavailable,}){
final _that = this;
switch (_that) {
case ProgressDto_Assessed() when assessed != null:
return assessed(_that);case ProgressDto_NoInstrumentAssigned() when noInstrumentAssigned != null:
return noInstrumentAssigned(_that);case ProgressDto_UnknownLevel() when unknownLevel != null:
return unknownLevel(_that);case ProgressDto_NotAMusician() when notAMusician != null:
return notAMusician(_that);case ProgressDto_Unavailable() when unavailable != null:
return unavailable(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( ProgressAssessmentDto assessment)?  assessed,TResult Function()?  noInstrumentAssigned,TResult Function( String rawLevel)?  unknownLevel,TResult Function()?  notAMusician,TResult Function( ErrorReportDto report)?  unavailable,required TResult orElse(),}) {final _that = this;
switch (_that) {
case ProgressDto_Assessed() when assessed != null:
return assessed(_that.assessment);case ProgressDto_NoInstrumentAssigned() when noInstrumentAssigned != null:
return noInstrumentAssigned();case ProgressDto_UnknownLevel() when unknownLevel != null:
return unknownLevel(_that.rawLevel);case ProgressDto_NotAMusician() when notAMusician != null:
return notAMusician();case ProgressDto_Unavailable() when unavailable != null:
return unavailable(_that.report);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( ProgressAssessmentDto assessment)  assessed,required TResult Function()  noInstrumentAssigned,required TResult Function( String rawLevel)  unknownLevel,required TResult Function()  notAMusician,required TResult Function( ErrorReportDto report)  unavailable,}) {final _that = this;
switch (_that) {
case ProgressDto_Assessed():
return assessed(_that.assessment);case ProgressDto_NoInstrumentAssigned():
return noInstrumentAssigned();case ProgressDto_UnknownLevel():
return unknownLevel(_that.rawLevel);case ProgressDto_NotAMusician():
return notAMusician();case ProgressDto_Unavailable():
return unavailable(_that.report);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( ProgressAssessmentDto assessment)?  assessed,TResult? Function()?  noInstrumentAssigned,TResult? Function( String rawLevel)?  unknownLevel,TResult? Function()?  notAMusician,TResult? Function( ErrorReportDto report)?  unavailable,}) {final _that = this;
switch (_that) {
case ProgressDto_Assessed() when assessed != null:
return assessed(_that.assessment);case ProgressDto_NoInstrumentAssigned() when noInstrumentAssigned != null:
return noInstrumentAssigned();case ProgressDto_UnknownLevel() when unknownLevel != null:
return unknownLevel(_that.rawLevel);case ProgressDto_NotAMusician() when notAMusician != null:
return notAMusician();case ProgressDto_Unavailable() when unavailable != null:
return unavailable(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class ProgressDto_Assessed extends ProgressDto {
  const ProgressDto_Assessed({required this.assessment}): super._();
  

 final  ProgressAssessmentDto assessment;

/// Create a copy of ProgressDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProgressDto_AssessedCopyWith<ProgressDto_Assessed> get copyWith => _$ProgressDto_AssessedCopyWithImpl<ProgressDto_Assessed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is ProgressDto_Assessed&&(identical(other.assessment, assessment) || other.assessment == assessment));
}


@override
int get hashCode {
    return Object.hash(runtimeType,assessment);
}

@override
String toString() {
    return 'ProgressDto.assessed(assessment: $assessment)';
}


}

/// @nodoc
abstract mixin class $ProgressDto_AssessedCopyWith<$Res> implements $ProgressDtoCopyWith<$Res> {
  factory $ProgressDto_AssessedCopyWith(ProgressDto_Assessed value, $Res Function(ProgressDto_Assessed) _then) = _$ProgressDto_AssessedCopyWithImpl;
@useResult
$Res call({
 ProgressAssessmentDto assessment
});




}
/// @nodoc
class _$ProgressDto_AssessedCopyWithImpl<$Res>
    implements $ProgressDto_AssessedCopyWith<$Res> {
  _$ProgressDto_AssessedCopyWithImpl(this._self, this._then);

  final ProgressDto_Assessed _self;
  final $Res Function(ProgressDto_Assessed) _then;

/// Create a copy of ProgressDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? assessment = null,}) {
  return _then(ProgressDto_Assessed(
assessment: null == assessment ? _self.assessment : assessment // ignore: cast_nullable_to_non_nullable
as ProgressAssessmentDto,
  ));
}


}

/// @nodoc


class ProgressDto_NoInstrumentAssigned extends ProgressDto {
  const ProgressDto_NoInstrumentAssigned(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is ProgressDto_NoInstrumentAssigned);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'ProgressDto.noInstrumentAssigned()';
}


}




/// @nodoc


class ProgressDto_UnknownLevel extends ProgressDto {
  const ProgressDto_UnknownLevel({required this.rawLevel}): super._();
  

 final  String rawLevel;

/// Create a copy of ProgressDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProgressDto_UnknownLevelCopyWith<ProgressDto_UnknownLevel> get copyWith => _$ProgressDto_UnknownLevelCopyWithImpl<ProgressDto_UnknownLevel>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is ProgressDto_UnknownLevel&&(identical(other.rawLevel, rawLevel) || other.rawLevel == rawLevel));
}


@override
int get hashCode {
    return Object.hash(runtimeType,rawLevel);
}

@override
String toString() {
    return 'ProgressDto.unknownLevel(rawLevel: $rawLevel)';
}


}

/// @nodoc
abstract mixin class $ProgressDto_UnknownLevelCopyWith<$Res> implements $ProgressDtoCopyWith<$Res> {
  factory $ProgressDto_UnknownLevelCopyWith(ProgressDto_UnknownLevel value, $Res Function(ProgressDto_UnknownLevel) _then) = _$ProgressDto_UnknownLevelCopyWithImpl;
@useResult
$Res call({
 String rawLevel
});




}
/// @nodoc
class _$ProgressDto_UnknownLevelCopyWithImpl<$Res>
    implements $ProgressDto_UnknownLevelCopyWith<$Res> {
  _$ProgressDto_UnknownLevelCopyWithImpl(this._self, this._then);

  final ProgressDto_UnknownLevel _self;
  final $Res Function(ProgressDto_UnknownLevel) _then;

/// Create a copy of ProgressDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? rawLevel = null,}) {
  return _then(ProgressDto_UnknownLevel(
rawLevel: null == rawLevel ? _self.rawLevel : rawLevel // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class ProgressDto_NotAMusician extends ProgressDto {
  const ProgressDto_NotAMusician(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is ProgressDto_NotAMusician);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'ProgressDto.notAMusician()';
}


}




/// @nodoc


class ProgressDto_Unavailable extends ProgressDto {
  const ProgressDto_Unavailable({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of ProgressDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProgressDto_UnavailableCopyWith<ProgressDto_Unavailable> get copyWith => _$ProgressDto_UnavailableCopyWithImpl<ProgressDto_Unavailable>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is ProgressDto_Unavailable&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'ProgressDto.unavailable(report: $report)';
}


}

/// @nodoc
abstract mixin class $ProgressDto_UnavailableCopyWith<$Res> implements $ProgressDtoCopyWith<$Res> {
  factory $ProgressDto_UnavailableCopyWith(ProgressDto_Unavailable value, $Res Function(ProgressDto_Unavailable) _then) = _$ProgressDto_UnavailableCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$ProgressDto_UnavailableCopyWithImpl<$Res>
    implements $ProgressDto_UnavailableCopyWith<$Res> {
  _$ProgressDto_UnavailableCopyWithImpl(this._self, this._then);

  final ProgressDto_Unavailable _self;
  final $Res Function(ProgressDto_Unavailable) _then;

/// Create a copy of ProgressDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(ProgressDto_Unavailable(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

// dart format on
