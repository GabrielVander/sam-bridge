// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'test_request_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$TestRequestState {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TestRequestState);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'TestRequestState()';
}


}

/// @nodoc
class $TestRequestStateCopyWith<$Res>  {
$TestRequestStateCopyWith(TestRequestState _, $Res Function(TestRequestState) __);
}


/// Adds pattern-matching-related methods to [TestRequestState].
extension TestRequestStatePatterns on TestRequestState {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( TestRequestState_Idle value)?  idle,TResult Function( TestRequestState_Drafting value)?  drafting,TResult Function( TestRequestState_Editing value)?  editing,TResult Function( TestRequestState_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case TestRequestState_Idle() when idle != null:
return idle(_that);case TestRequestState_Drafting() when drafting != null:
return drafting(_that);case TestRequestState_Editing() when editing != null:
return editing(_that);case TestRequestState_Failure() when failure != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( TestRequestState_Idle value)  idle,required TResult Function( TestRequestState_Drafting value)  drafting,required TResult Function( TestRequestState_Editing value)  editing,required TResult Function( TestRequestState_Failure value)  failure,}){
final _that = this;
switch (_that) {
case TestRequestState_Idle():
return idle(_that);case TestRequestState_Drafting():
return drafting(_that);case TestRequestState_Editing():
return editing(_that);case TestRequestState_Failure():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( TestRequestState_Idle value)?  idle,TResult? Function( TestRequestState_Drafting value)?  drafting,TResult? Function( TestRequestState_Editing value)?  editing,TResult? Function( TestRequestState_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case TestRequestState_Idle() when idle != null:
return idle(_that);case TestRequestState_Drafting() when drafting != null:
return drafting(_that);case TestRequestState_Editing() when editing != null:
return editing(_that);case TestRequestState_Failure() when failure != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  idle,TResult Function()?  drafting,TResult Function( TestRequestDto request,  Uint8List pdf,  Uint8List preview,  String fileName)?  editing,TResult Function( ErrorReportDto report)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case TestRequestState_Idle() when idle != null:
return idle();case TestRequestState_Drafting() when drafting != null:
return drafting();case TestRequestState_Editing() when editing != null:
return editing(_that.request,_that.pdf,_that.preview,_that.fileName);case TestRequestState_Failure() when failure != null:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  idle,required TResult Function()  drafting,required TResult Function( TestRequestDto request,  Uint8List pdf,  Uint8List preview,  String fileName)  editing,required TResult Function( ErrorReportDto report)  failure,}) {final _that = this;
switch (_that) {
case TestRequestState_Idle():
return idle();case TestRequestState_Drafting():
return drafting();case TestRequestState_Editing():
return editing(_that.request,_that.pdf,_that.preview,_that.fileName);case TestRequestState_Failure():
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  idle,TResult? Function()?  drafting,TResult? Function( TestRequestDto request,  Uint8List pdf,  Uint8List preview,  String fileName)?  editing,TResult? Function( ErrorReportDto report)?  failure,}) {final _that = this;
switch (_that) {
case TestRequestState_Idle() when idle != null:
return idle();case TestRequestState_Drafting() when drafting != null:
return drafting();case TestRequestState_Editing() when editing != null:
return editing(_that.request,_that.pdf,_that.preview,_that.fileName);case TestRequestState_Failure() when failure != null:
return failure(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class TestRequestState_Idle extends TestRequestState {
  const TestRequestState_Idle(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TestRequestState_Idle);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'TestRequestState.idle()';
}


}




/// @nodoc


class TestRequestState_Drafting extends TestRequestState {
  const TestRequestState_Drafting(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TestRequestState_Drafting);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'TestRequestState.drafting()';
}


}




/// @nodoc


class TestRequestState_Editing extends TestRequestState {
  const TestRequestState_Editing({required this.request, required this.pdf, required this.preview, required this.fileName}): super._();
  

 final  TestRequestDto request;
 final  Uint8List pdf;
 final  Uint8List preview;
 final  String fileName;

/// Create a copy of TestRequestState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TestRequestState_EditingCopyWith<TestRequestState_Editing> get copyWith => _$TestRequestState_EditingCopyWithImpl<TestRequestState_Editing>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TestRequestState_Editing&&(identical(other.request, request) || other.request == request)&&const DeepCollectionEquality().equals(other.pdf, pdf)&&const DeepCollectionEquality().equals(other.preview, preview)&&(identical(other.fileName, fileName) || other.fileName == fileName));
}


@override
int get hashCode {
    return Object.hash(runtimeType,request,const DeepCollectionEquality().hash(pdf),const DeepCollectionEquality().hash(preview),fileName);
}

@override
String toString() {
    return 'TestRequestState.editing(request: $request, pdf: $pdf, preview: $preview, fileName: $fileName)';
}


}

/// @nodoc
abstract mixin class $TestRequestState_EditingCopyWith<$Res> implements $TestRequestStateCopyWith<$Res> {
  factory $TestRequestState_EditingCopyWith(TestRequestState_Editing value, $Res Function(TestRequestState_Editing) _then) = _$TestRequestState_EditingCopyWithImpl;
@useResult
$Res call({
 TestRequestDto request, Uint8List pdf, Uint8List preview, String fileName
});




}
/// @nodoc
class _$TestRequestState_EditingCopyWithImpl<$Res>
    implements $TestRequestState_EditingCopyWith<$Res> {
  _$TestRequestState_EditingCopyWithImpl(this._self, this._then);

  final TestRequestState_Editing _self;
  final $Res Function(TestRequestState_Editing) _then;

/// Create a copy of TestRequestState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? pdf = null,Object? preview = null,Object? fileName = null,}) {
  return _then(TestRequestState_Editing(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as TestRequestDto,pdf: null == pdf ? _self.pdf : pdf // ignore: cast_nullable_to_non_nullable
as Uint8List,preview: null == preview ? _self.preview : preview // ignore: cast_nullable_to_non_nullable
as Uint8List,fileName: null == fileName ? _self.fileName : fileName // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class TestRequestState_Failure extends TestRequestState {
  const TestRequestState_Failure({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of TestRequestState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TestRequestState_FailureCopyWith<TestRequestState_Failure> get copyWith => _$TestRequestState_FailureCopyWithImpl<TestRequestState_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TestRequestState_Failure&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'TestRequestState.failure(report: $report)';
}


}

/// @nodoc
abstract mixin class $TestRequestState_FailureCopyWith<$Res> implements $TestRequestStateCopyWith<$Res> {
  factory $TestRequestState_FailureCopyWith(TestRequestState_Failure value, $Res Function(TestRequestState_Failure) _then) = _$TestRequestState_FailureCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$TestRequestState_FailureCopyWithImpl<$Res>
    implements $TestRequestState_FailureCopyWith<$Res> {
  _$TestRequestState_FailureCopyWithImpl(this._self, this._then);

  final TestRequestState_Failure _self;
  final $Res Function(TestRequestState_Failure) _then;

/// Create a copy of TestRequestState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(TestRequestState_Failure(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

// dart format on
